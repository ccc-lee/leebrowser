# leebrowser

[English](README.md) | 繁體中文

用 [Lee](https://github.com/ccc-lee/lee) 寫的小瀏覽器，建構在 [leegui](https://github.com/ccc-lee/leegui) 上。
網頁是 **HTML + CSS + Lee**：HTML 和 CSS 只支援最新標準的最小子集，別的瀏覽器用 JavaScript 的地方，這裡用 Lee。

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

網頁的程式先經過型別檢查（有定理的話也檢查證明）才執行。它是純函數，把事件變成一串對網頁的變更，碰不到檔案、行程和網路。

## 建置與執行（macOS）

需要 Rust、Xcode Command Line Tools 和 `lee`（`cargo install lee`）。兩個 repo 放在同一層：

```sh
git clone https://github.com/ccc-lee/leegui
git clone https://github.com/ccc-lee/leebrowser
cd leebrowser
sh build.sh                                # leegui 的原生函式庫、網頁程式執行器、build/leebrowser
./build/leebrowser                         # 開 examples/index.html
./build/leebrowser examples/snake.html     # 開檔案，或開網址：./build/leebrowser example.com
```

要在這個目錄執行（或把 `LEEPAGE` 設成 `native/target/release/leepage` 的路徑）。
也可以用 `lee run -- examples/snake.html`，但每次會先檢查 Lee 的函式庫，要等幾秒。

## 測試

```sh
lee test                                   # HTML、CSS、網址，以及網頁程式不能做的事
sh tests/ui.sh                             # 在真正的視窗裡操作瀏覽器
```

## 文件

[doc/design.md](doc/design.md)：架構、HTML 與 CSS 子集、網頁 API、安全範圍、進度。

## 授權

[MIT](LICENSE)
