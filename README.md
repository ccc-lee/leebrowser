# leebrowser

English | [繁體中文](README.tw.md)

A small browser written in [Lee](https://github.com/ccc-lee/lee) on [leegui](https://github.com/ccc-lee/leegui).
Pages can be programmed in **JavaScript and Lee**, also both on one page, and ordinary websites work.

- **Websites** go to the system's WebView as they are, in a view of their own that has no way to the browser itself.
- **Lee pages**, files without JavaScript, are parsed and drawn by Lee: a minimal subset of HTML and CSS.

```html
<p id="n">0</p>
<button lee-onclick="bump 1">Lee: +1</button>
<button onclick="lee('add', 1)">JavaScript calls Lee</button>

<script type="text/lee">
def init : Nat := 0

def bump (k : Nat) : Page Nat Unit := do
  modify (· + k)
  setText "n" (toString (← get))
  emit "count" (toString (← get))   -- an event for JavaScript
def add : Page Nat Unit := do bump ((← value).toNat?.getD 1)
</script>
```

In a page without JavaScript, plain `onclick="bump 1"` is Lee.

A page's Lee program is type checked (its theorems too) before it runs, and it is a pure function from an event to a list
of changes: it cannot reach files, processes or the network.

## Build and run (macOS)

Needs Rust, the Xcode Command Line Tools and `lee` (`cargo install lee`). The two repositories sit side by side:

```sh
git clone https://github.com/ccc-lee/leegui
git clone https://github.com/ccc-lee/leebrowser
cd leebrowser
sh build.sh                                # leegui's native library, the page runner, build/leebrowser
./build/leebrowser                         # examples/index.html
./build/leebrowser examples/snake.html     # a Lee page
./build/leebrowser examples/both.html      # JavaScript and Lee on one page
./build/leebrowser zh.wikipedia.org        # a website
```

Run it from this directory (or set `LEEPAGE` to the path of `native/target/release/leepage`).
`lee run -- examples/snake.html` works too, but checks Lee's library first, which takes some seconds.

## Tests

```sh
lee test                                   # HTML, CSS, addresses, and what a page's program may not do
sh tests/ui.sh                             # drives the built browser in a real window
```

## Documentation

[doc/design.md](doc/design.md) (Traditional Chinese): the architecture, the HTML and CSS subset, the page API, what
is and is not protected, and the roadmap.

## License

[MIT](LICENSE)
