# leebrowser

English | [繁體中文](README.tw.md)

A small browser written in [Lee](https://github.com/ccc-lee/lee) on [leegui](https://github.com/ccc-lee/leegui).
Pages are **HTML + CSS + Lee**: a minimal subset of today's HTML and CSS, and Lee where other browsers have JavaScript.

```html
<p id="n">0</p>
<button onclick="add 1">+1</button>

<script type="text/lee">
def init : Nat := 0

def add (k : Nat) : Page Nat Unit := do
  modify (· + k)
  setText "n" (toString (← get))
</script>
```

A page's program is type checked (its theorems too) before it runs, and it is a pure function from an event to a list
of changes: it cannot reach files, processes or the network. Only a page that you start with a folder can read and write
the files in that folder.

## Build and run (macOS)

Needs Rust, the Xcode Command Line Tools and `lee` (`cargo install lee`). The two repositories sit side by side:

```sh
git clone https://github.com/ccc-lee/leegui
git clone https://github.com/ccc-lee/leebrowser
cd leebrowser
sh build.sh                                # leegui's native library, the page runner, build/leebrowser
./build/leebrowser                         # examples/index.html
./build/leebrowser examples/snake.html     # a file, or an address: ./build/leebrowser example.com
```

Run it from this directory (or set `LEEPAGE` to the path of `native/target/release/leepage`).
`lee run -- examples/snake.html` works too, but checks Lee's library first, which takes some seconds.

## The editor

`apps/editor` is an editor in HTML, CSS and Lee that looks like Visual Studio Code (its texts are in Traditional Chinese).
`--folder` names the folder it may read and write:

```sh
./build/leebrowser --folder ~/my-project apps/editor/index.html
```

It has a file tree, tabs, colours for Lee, HTML, CSS, Markdown, Rust and other languages, files with ⌘P, commands with
⌘⇧P, find and replace with ⌘F and search in the folder with ⌘⇧F. Work that is not saved stays in `.editor-drafts/` in the
folder and comes back the next time.

## Tests

```sh
lee test                                   # HTML, CSS, addresses, and what a page's program may not do
sh tests/ui.sh                             # drives the built browser in a real window
sh tests/keys.sh                           # macOS: real key presses in the editor (do not type meanwhile)
```

## Documentation

[doc/design.md](doc/design.md) (Traditional Chinese): the architecture, the HTML and CSS subset, the page API, what
is and is not protected, and the roadmap.

## License

[MIT](LICENSE)
