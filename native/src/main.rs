//! `leepage PORT`: runs the Lee program of one page for leebrowser, in a process of its own.
//!
//! It connects to the browser on 127.0.0.1:PORT. Both ways, a message is its length in bytes, a line
//! break and the text. The first one is the program; the answer is empty when it is ready, else the
//! error. Each one after it is an event, answered with the changes to the page (`src/Page.lee`).
//!
//! What keeps a page's program harmless:
//! - nothing of it runs while it is being checked (`main` turns off the VM for tactics and the SMT
//!   solver), and it can import `Std` only;
//! - `effects` walks everything the program can reach and turns it down if a primitive of the VM in
//!   there is not on the list of pure ones: no files, processes, network, clock, memory or C;
//! - `watch` ends the process when an answer takes too long;
//! - `Limited` ends it when it uses too much memory.

use lee_core::{Expr, Name};
use lee_syntax::lexer::{lex, Tok};
use lee_vm::erase::Ir;
use lee_vm::value::Value;
use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::HashSet;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::time::{Duration, Instant};

const MEMORY: usize = 1 << 30;
const CHECK_SECONDS: u64 = 20;
const EVENT_SECONDS: u64 = 3;

/// The page API, in front of every page's program.
const PAGE: &str = include_str!("../../src/Page.lee");

struct Limited;
static USED: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Limited {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if USED.fetch_add(l.size(), Relaxed) + l.size() > MEMORY {
            std::process::abort();
        }
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        USED.fetch_sub(l.size(), Relaxed);
        System.dealloc(p, l)
    }
}

#[global_allocator]
static ALLOC: Limited = Limited;

/// When the current answer is due, in milliseconds since the start; 0 while waiting for the browser.
static DUE: AtomicU64 = AtomicU64::new(0);

fn watch(start: Instant) {
    loop {
        std::thread::sleep(Duration::from_millis(100));
        let due = DUE.load(Relaxed);
        if due != 0 && start.elapsed().as_millis() as u64 > due {
            std::process::exit(3);
        }
    }
}

fn receive(r: &mut impl BufRead) -> Option<String> {
    let mut n = String::new();
    r.read_line(&mut n).ok()?;
    let mut buf = vec![0; n.trim().parse().ok()?];
    r.read_exact(&mut buf).ok()?;
    String::from_utf8(buf).ok()
}

fn send(w: &mut TcpStream, s: &str) -> std::io::Result<()> {
    w.write_all(format!("{}\n{s}", s.len()).as_bytes())
}

/// Splits the program into its imports, of `Std` only, and the rest.
fn split(program: &str) -> Result<(String, String), String> {
    let (mut imports, mut body) = (String::new(), String::new());
    for (i, line) in program.lines().enumerate() {
        if let Some(m) = line.strip_prefix("import ") {
            let std = m.trim().strip_prefix("Std.").unwrap_or("");
            if std.is_empty() || !std.chars().all(|c| c.is_ascii_alphanumeric()) {
                return Err(format!("{}: a page can only import modules of Std", i + 1));
            }
            imports += &format!("{line}\n");
        } else {
            body += line;
        }
        body.push('\n');
    }
    match lex(&body)
        .map_err(|e| format!("{}: {}", e.pos.line, e.msg))?
        .iter()
        .find(|t| t.tok == Tok::Ident("import".into()))
    {
        Some(t) => Err(format!("{}: an import starts its line", t.pos.line)),
        None => Ok((imports, body)),
    }
}

fn globals(ir: &Ir, out: &mut Vec<Name>) {
    match ir {
        Ir::Global(n) => out.push(n.clone()),
        Ir::Lam(_, b) => globals(b, out),
        Ir::App(f, xs) => {
            globals(f, out);
            xs.iter().for_each(|x| globals(x, out));
        }
        Ir::Let(_, x, b) => {
            globals(x, out);
            globals(b, out);
        }
        Ir::Ctor(_, xs) => xs.iter().for_each(|x| globals(x, out)),
        Ir::Case(s, arms) => {
            globals(s, out);
            arms.iter().for_each(|(_, b)| globals(b, out));
        }
        Ir::Var(_) | Ir::Lit(_) | Ir::Erased | Ir::Panic(_) | Ir::Str(_) => {}
    }
}

/// The first primitive that `roots` can reach and that is not a pure function.
fn effects(src: &lee_vm::Source, roots: &[&str]) -> Result<Option<String>, String> {
    let mut todo: Vec<Name> = roots.iter().map(|r| Name::from(*r)).collect();
    let mut seen: HashSet<Name> = HashSet::new();
    while let Some(n) = todo.pop() {
        if !seen.insert(n.clone()) {
            continue;
        }
        match lee_vm::prim_name(src, &n) {
            Some(p) => {
                let kind = p.split('.').next().unwrap_or("");
                if !["Nat", "String", "Array", "Float", "panic"].contains(&kind) {
                    return Ok(Some(p));
                }
            }
            None => globals(&lee_vm::global_ir(src, &n)?, &mut todo),
        }
    }
    Ok(None)
}

fn serve(mut out: TcpStream, start: Instant) -> Option<()> {
    let mut inp = BufReader::new(out.try_clone().ok()?);
    let due = |s: u64| DUE.store(start.elapsed().as_millis() as u64 + s * 1000, Relaxed);
    let program = receive(&mut inp)?;
    due(CHECK_SECONDS);
    let (imports, body) = match split(&program) {
        Ok(p) => p,
        Err(e) => return send(&mut out, &e).ok(),
    };
    let text = format!("{imports}{PAGE}\nopen Page\n{body}");
    let before = (text.lines().count() - body.lines().count()) as u32;
    let mut el = lee_elab::Elaborator::new();
    if let Err(d) = el.elab_file("/page.lee", &text) {
        return send(
            &mut out,
            &format!("{}: {}", d.pos.line.saturating_sub(before), d.msg),
        )
        .ok();
    }
    let defs = el
        .st
        .runtime
        .iter()
        .map(|(n, d)| (n.clone(), (d.lparams.clone(), d.value.clone())));
    let defs = defs.collect();
    let src = || lee_vm::Source {
        env: el.env(),
        defs: &defs,
        externs: &el.st.externs,
        inline: &el.st.macro_inline,
    };
    match effects(&src(), &["page_init", "page_step"]) {
        Ok(None) => {}
        Ok(Some(p)) => {
            return send(
                &mut out,
                &format!("0: the program uses `{p}`, which a page may not"),
            )
            .ok()
        }
        Err(e) => return send(&mut out, &format!("0: {e}")).ok(),
    }
    let mut vm = lee_vm::Program::new(src(), Box::new(std::io::sink()));
    let mut value = |n: &str| vm.eval(&Expr::cnst(n.into(), vec![]));
    let (mut state, step) = match (value("page_init"), value("page_step")) {
        (Ok(s), Ok(f)) => (s, f),
        (Err(e), _) | (_, Err(e)) => return send(&mut out, &format!("0: {e}")).ok(),
    };
    send(&mut out, "").ok()?;
    loop {
        DUE.store(0, Relaxed);
        let event = receive(&mut inp)?;
        due(EVENT_SECONDS);
        // A handler that panics leaves the state as it was.
        let changes = match vm
            .m
            .call(step.clone(), vec![state.clone(), Value::string(&event)])
        {
            Ok(r) => {
                let (_, mut fields) = r.view()?;
                let changes = fields.pop()?.to_string_value()?;
                state = fields.pop()?;
                changes
            }
            Err(e) => format!("log\u{1f}{e}"),
        };
        send(&mut out, &changes).ok()?;
    }
}

fn main() {
    let start = Instant::now();
    // Checking a program: no VM for `run_tac` (the kernel evaluates it), no solver for `smt`, no proof cache.
    std::env::set_var("LEE_META_WHNF", "1");
    std::env::set_var("LEE_Z3", "/nonexistent");
    std::env::remove_var("LEE_CACHE_DIR");
    let Some(port) = std::env::args().nth(1).and_then(|p| p.parse::<u16>().ok()) else {
        eprintln!("usage: leepage PORT (leebrowser starts it)");
        std::process::exit(2);
    };
    let Ok(browser) = TcpStream::connect(("127.0.0.1", port)) else {
        std::process::exit(1);
    };
    std::thread::spawn(move || watch(start));
    // The checker recurses deeply, as `lee` itself does.
    let page = std::thread::Builder::new().stack_size(256 << 20);
    let _ = page.spawn(move || serve(browser, start)).map(|t| t.join());
}
