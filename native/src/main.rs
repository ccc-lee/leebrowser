//! `leepage PORT SECONDS`: runs the Lee program of one page for leebrowser, in a process of its own.
//!
//! It connects to the browser on 127.0.0.1:PORT. Both ways, a message is its length in bytes, a line
//! break and the text. The first one is the program; the answer is empty when it is ready, else the
//! error. Each one after it is an event (`Fields::read`), answered with the changes to the page
//! (`src/Page.lee`): U+001E between them, U+001F between the parts of one.
//!
//! What keeps a page's program harmless:
//! - nothing of it runs while it is being checked (`main` turns off the VM for tactics and the SMT
//!   solver), and it can import `Std` only;
//! - `effects` walks everything the program can reach and turns it down if a primitive of the VM in
//!   there is not on the list of pure ones: no files, processes, network, clock, memory or C;
//! - `watch` ends the process when an answer takes too long (SECONDS for an event);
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

/// The page's form fields. The browser sends what changed in them, so that a long text does not travel
/// for every key that is pressed.
#[derive(Default)]
struct Fields(Vec<(String, Vec<u16>, Value)>);

impl Fields {
    fn set(&mut self, id: &str, start: usize, removed: usize, new: &str) -> Option<()> {
        let i = match self.0.iter().position(|f| f.0 == id) {
            Some(i) => i,
            None => {
                self.0.push((id.into(), vec![], Value::Erased));
                self.0.len() - 1
            }
        };
        let text = &mut self.0[i].1;
        text.get(start..start.checked_add(removed)?)?;
        text.splice(start..start + removed, new.encode_utf16());
        let text = String::from_utf16_lossy(text);
        let lines = Value::list(text.split('\n').map(Value::string).collect());
        let value = Value::ctor(0, vec![Value::string(&text), lines]);
        self.0[i].2 = Value::ctor(0, vec![Value::string(id), value]);
        Some(())
    }

    /// An event: the handler's number, the nine parts after `key` that `Page.Env.event` has, then `id,
    /// start, removed, new text` for each field that changed, in UTF-16 units. The arguments of `Page.step`.
    fn read(&mut self, event: &str) -> Option<Vec<Value>> {
        let parts: Vec<&str> = event.split('\u{1f}').collect();
        let (about, changed) = parts.get(1..)?.split_at_checked(10)?;
        for c in changed.chunks(4) {
            let [id, start, removed, new] = c else {
                return None;
            };
            self.set(id, start.parse().ok()?, removed.parse().ok()?, new)?;
        }
        let (value, target) = (parts[2], parts[3]);
        let mut about: Vec<Value> = about.iter().map(|p| Value::string(p)).collect();
        if target.is_empty() {
            // Field `""` is the event's own value, for `valueLines`.
            let old = self.0.iter().find(|f| f.0.is_empty()).map_or(0, |f| f.1.len());
            self.set("", 0, old, value)?;
        } else if value.is_empty() {
            // It is the value of a field, which the browser does not send twice.
            if let Some(f) = self.0.iter().find(|f| f.0 == target) {
                about[1] = f.2.view()?.1.pop()?.view()?.1.swap_remove(0);
            }
        }
        Some(vec![
            Value::string(parts[0]),
            Value::list(about),
            Value::list(self.0.iter().map(|f| f.2.clone()).collect()),
        ])
    }
}

/// The changes that a handler left, as text.
fn changes(v: &Value) -> Option<String> {
    let mut out = String::new();
    for (i, change) in v.list_items()?.iter().enumerate() {
        out += if i == 0 { "" } else { "\u{1e}" };
        for (j, part) in change.list_items()?.iter().enumerate() {
            out += if j == 0 { "" } else { "\u{1f}" };
            out.extend(part.to_string_value()?.chars().filter(|c| !matches!(c, '\u{1e}' | '\u{1f}')));
        }
    }
    Some(out)
}

fn serve(mut out: TcpStream, start: Instant, seconds: u64) -> Option<()> {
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
    let mut fields = Fields::default();
    loop {
        DUE.store(0, Relaxed);
        let event = receive(&mut inp)?;
        due(seconds);
        let mut args = vec![state.clone()];
        args.extend(fields.read(&event)?);
        // A handler that panics leaves the state as it was.
        let answer = match vm.m.call(step.clone(), args) {
            Ok(r) => {
                let (_, mut pair) = r.view()?;
                let answer = changes(&pair.pop()?)?;
                state = pair.pop()?;
                answer
            }
            Err(e) => format!("log\u{1f}{e}"),
        };
        send(&mut out, &answer).ok()?;
    }
}

fn main() {
    let start = Instant::now();
    // Checking a program: no VM for `run_tac` (the kernel evaluates it), no solver for `smt`, no proof cache.
    std::env::set_var("LEE_META_WHNF", "1");
    std::env::set_var("LEE_Z3", "/nonexistent");
    std::env::remove_var("LEE_CACHE_DIR");
    let mut args = std::env::args().skip(1);
    let port = args.next().and_then(|p| p.parse::<u16>().ok());
    let seconds = args.next().and_then(|s| s.parse::<u64>().ok());
    let (Some(port), Some(seconds)) = (port, seconds) else {
        eprintln!("usage: leepage PORT SECONDS (leebrowser starts it)");
        std::process::exit(2);
    };
    let Ok(browser) = TcpStream::connect(("127.0.0.1", port)) else {
        std::process::exit(1);
    };
    std::thread::spawn(move || watch(start));
    // The checker recurses deeply, as `lee` itself does.
    let page = std::thread::Builder::new().stack_size(256 << 20);
    let _ = page.spawn(move || serve(browser, start, seconds)).map(|t| t.join());
}
