# leebrowser 的設計

目標：用 [Lee](https://github.com/ccc-lee/lee) 寫一個盡可能小的瀏覽器。網頁由 HTML、CSS 和 Lee 組成，沒有 JavaScript。

## 架構

```mermaid
flowchart LR
  NET["檔案 / curl"] --> FETCH["Fetch.lee"]
  FETCH --> HTML["Html.lee<br>解析成樹"] --> MAIN["Main.lee"]
  FETCH --> CSS["Css.lee<br>留下子集"] --> MAIN
  MAIN -- "乾淨的 HTML、CSS" --> WV["leegui 的 WebView<br>排版與繪製"]
  WV -- "事件" --> MAIN
  MAIN -- "程式、事件" --> LP["leepage（Rust）<br>檢查並執行網頁的 Lee"]
  LP -- "要做的變更" --> MAIN
```

| 檔案 | 工作 |
|---|---|
| `src/Html.lee` | HTML 的解析與輸出，允許的標籤、屬性、事件 |
| `src/Css.lee` | CSS 的解析與輸出，允許的屬性與虛擬類別 |
| `src/Fetch.lee` | 網址解析、讀檔、用 `curl` 讀 http(s) |
| `src/Page.lee` | 網頁程式用的 API |
| `src/Files.lee` | 啟動時給了資料夾的那一頁，能對檔案做什麼 |
| `src/Script.lee` | 每一頁一個 `leepage` 行程，用本機 socket 溝通 |
| `src/Main.lee` | 視窗、上一頁／下一頁、把以上接起來 |
| `native/src/main.rs` | `leepage`：用 lee 自己的 crate（`lee-elab`、`lee-vm`）檢查並執行網頁程式 |

leegui 本來就是系統的 WebView，所以排版與繪製交給它，Lee 只做它該做的：讀懂網頁、決定什麼可以留下、執行程式。自己寫排版引擎會讓專案大好幾倍。
視窗裡有一小段 JavaScript（在 `Main.lee` 的 `shell`），負責工具列、收事件和套用變更。那是瀏覽器自己的程式，網頁的 JavaScript 一律不執行。

用 `curl` 而不用 `Std.Http`，是因為 Lee 的 TLS 目前只在 `lee run` 可用，`lee build` 的執行檔沒有。

## HTML 子集

依 HTML Living Standard 的寫法，可省略的結尾標籤（`</p>`、`</li>`、`</td>` 等）可以省略。

- **區塊**：`body header nav main section article aside footer h1`–`h6 p div hr pre blockquote figure figcaption`
- **清單、表格**：`ol ul li dl dt dd table caption thead tbody tfoot tr th td`
- **文字**：`a em strong small code kbd samp sub sup mark span br b i u s q cite time abbr img`
- **表單**：`form label input button select option textarea fieldset legend progress meter output`
- **互動**：`details summary`
- **文件**：`title`、`style`、`<link rel="stylesheet">`、`<script type="text/lee">`

其他標籤只留下內容；`script`、`iframe`、`svg`、`object`、`video` 等連內容一起丟掉。允許的屬性列在 `Html.attrNames`。

## CSS 子集

選擇器用 CSS 本來的寫法（型別、類別、id、屬性、組合、`Css.pseudos` 裡的虛擬類別）。屬性列在 `Css.properties`，包含 flex、grid、自訂屬性（`--x`、`var()`）、`calc()`。`@` 規則只有 `@media`。不支援巢狀規則、動畫和 `url()`。`html`、`body`、`:root` 都是指網頁的 `body`。

## 網頁裡的 Lee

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

- `init` 是網頁的狀態，型別自己定。沒有 `init` 的網頁，狀態是 `Unit`。
- `onclick="…"` 裡是型別為 `Page σ Unit` 的 Lee 運算式，網頁載入時就檢查型別。
- `setHtml` 產生的 HTML 也可以寫 `onclick="名稱"`，名稱是程式裡單行寫成 `def 名稱 : Page …` 的定義，或網頁上原本就有的運算式。用 `data-value` 傳資料。
- `<script type="text/lee" src="…">` 可以把程式放在另一個檔案。
- 程式可以 `import Std.…`。每次載入都會重新檢查那個模組：`Std.HashMap` 約 1 秒，`Std.Int`、`Std.Json` 約 7 到 9 秒（在開發用的 Linux 機器上量的），小數和負數可以改用核心內建的 `Float`。
- 欄位很長也不慢：每個事件只送欄位裡改過的那一段，`leepage` 保管完整的內容，並先分好行（`lines`）。VM 逐字處理 20 萬字要 0.3 秒，所以整份文字的工作盡量用 `lines`、`take`、`drop`、`++` 這些內建運算。
- 錯誤訊息的行號從 `<script>` 那一行算起。

事件：`click input change select submit keydown load tick file unload`。`load` 和 `tick` 寫在 `body` 上，`tick="140"` 是間隔的毫秒數；`body` 上的 `onkeydown` 收得到整頁的按鍵。`select` 是文字欄位的游標移動了。`unload` 寫在 `body` 上，在離開網頁或關閉視窗前執行，這時只剩寫檔案有作用。事件只交給最近一個有處理程式的元素。

有 `onkeydown` 的元素可以用 `keys="Mod+s Alt+ArrowUp Escape"` 列出它要的鍵，這些鍵就不再做原來的事，其他鍵它看不到，交給外層。`Mod` 在 Mac 上是 ⌘，在別處是 Ctrl。沒有 `keys` 時收得到所有不含 ⌘ 和 Ctrl 的鍵。

| API | 作用 |
|---|---|
| `get`、`set s`、`modify f` | 狀態 |
| `value` | 觸發事件的元素的 `data-value` 或值（勾選框是 `"true"`／`"false"`） |
| `field id` | 有 `id` 的表單欄位的值 |
| `key` | 按下的鍵；`input` 事件是輸入的種類（`"insertLineBreak"` 是換行） |
| `lines id` | 欄位的值，分成一行一行 |
| `target`、`focused`、`selection` | 有處理程式的元素、游標所在的欄位、選取範圍的兩端（行、欄，從 0 算） |
| `setText id s`、`setHtml id s` | 換掉內容；使用者輸入的文字放進 HTML 前先用 `esc` |
| `setAttr id 名稱 值`、`removeAttr id 名稱`、`setValue id 值`、`focus id` | 屬性、欄位的值、焦點 |
| `setRows id 起點 個數 html`、`setLines id 起點 個數 文字` | 只換掉其中幾個子元素；`setLines` 一行文字是一個 `div` |
| `edit id 位置 舊 新` | 像打字一樣改欄位裡的字，可以復原；那裡已經不是 `舊` 就不動 |
| `select id 頭 尾`、`reveal id 位置` | 選取並捲過去；只捲過去 |
| `soon` | 這個事件之後馬上再來一次 `tick`：長的工作分段做，網頁才不會停住 |
| `go 網址` | 開另一頁 |
| `log s` | 印在啟動瀏覽器的終端機 |

## 檔案

```sh
./build/leebrowser --folder 資料夾 網頁.html
```

使用者啟動瀏覽器時指定一個資料夾和一個網頁，只有那一頁的程式能讀寫那個資料夾裡的檔案。網址列右邊會顯示這一頁拿到的資料夾。沒有 `--folder`，或換到別的網頁，就和以前一樣碰不到檔案。

網頁程式仍然是純函數：它只提出要求，由瀏覽器（`Files.run`）決定做不做，結果用 `file` 事件（`<body onfile="…">`）送回來。那時 `key` 是函數名稱，`path` 是路徑，`error` 是失敗的原因，`value`、`valueLines` 是內容。

| API | 作用 |
|---|---|
| `listFolder 路徑` | 一層的內容，一行一個：`d 資料夾`、`f 檔案`、`l 連結` |
| `listAll`、`searchFiles 文字` | 所有檔案（最多 5000 個）、含有這段文字的行（最多 500 行或 3 秒）；不看 `.` 開頭的資料夾、`node_modules`、`target`、`build` |
| `readFile 路徑` | 讀 UTF-8 文字檔，最大 2 MB |
| `writeFile 路徑 內容` | 檔案和這一頁最後一次讀寫時一樣才寫，否則 `error` 是 `"changed"`；沒有的檔案就建立 |
| `overwriteFile 路徑 內容` | 不管原來是什麼都寫 |
| `fileChanged 路徑` | 檔案被別的程式改過才回答 |
| `renameFile`、`removeFile` | 改名（不蓋掉別的檔案）、刪除檔案或空資料夾 |

## 安全

網頁的程式是陌生人寫的，所以它是**純函數**：`Page σ α` 就是「事件和狀態 → 新狀態和一串變更」。它不直接碰網頁，只能提出變更，由瀏覽器用同一套子集過濾後才執行。

有保護的：

- **檔案、行程、網路、時鐘、環境變數、C 函數、原始記憶體**：`leepage` 執行前走過程式能到達的每一個定義，只要碰到不是純函數的 VM 基本運算就拒絕。只靠型別不夠，因為程式可以用 `@[extern]` 或 `unfolding IO` 把有副作用的運算包成純的型別。
- **檢查期**：Lee 的 `run_tac` 在檢查證明時就會執行程式，`smt` 會啟動外部程式，兩者在 `leepage` 裡都關掉了。
- **當掉、跑不完、吃光記憶體**：網頁程式在自己的行程裡。檢查超過 20 秒、一個事件超過 3 秒（用 `--folder` 拿到資料夾的網頁是 60 秒，免得結束它時弄丟內容）或記憶體超過 1 GB 就結束，瀏覽器不受影響。
- **HTML 注入**：網頁和 `setHtml` 的內容都重新輸出，只有清單上的標籤和屬性。視窗另有 CSP，只允許瀏覽器自己的那段 JavaScript。
- **本機檔案**：從 http(s) 來的網頁不能連到、讀取 `file:`。
- **`--folder` 的範圍**：路徑不能有 `..`、不能是絕對路徑，任何一段是符號連結就拒絕。`.git` 不能讀寫（裡面的 hook 是 git 會執行的程式）。只能給本機檔案的網頁，不能給網站。
- **檔案內容傳不出去**：拿到資料夾的網頁不能上網，圖片、樣式、程式都不從網路載入，也不能用 `go` 或連結離開。它把資料寫成別的網頁也沒用，因為它開不了那一頁。

沒有保護的：

- 拿到資料夾的網頁可以改掉、刪掉裡面的任何檔案，包括你之後會執行的程式。只把資料夾給你信任的網頁。
- 檢查符號連結和讀寫檔案是分開的兩步，另一個程式剛好在中間換掉檔案就擋不住，`writeFile` 的比對也一樣。硬連結看不出來。
- 沒有作業系統層級的沙箱。如果 `lee-elab`、`lee-vm` 或 WebView 本身有漏洞，網頁程式就有你的帳號的權限。
- 網頁可以把你在它上面輸入的內容送出去（`go`，或圖片的網址），也可以讓你的電腦對區域網路發出 GET，和一般瀏覽器一樣。
- 從磁碟開啟的網頁可以把其他本機檔案當成圖片、樣式或程式載入。
- 沒有 cookie、快取和登入，也沒有「不安全的連線」提示。

升級 `native/Cargo.toml` 裡的 lee 版本後，要重跑 `tests/ScriptTest.lee`：上面的保護依賴 lee 的內部做法。

## `apps/editor`

編輯器是一個普通的網頁：`index.html`、`editor.css`、`highlight.lee`（上色）、`editor.lee`（其他）。`tests/ui/editor-*.js` 在視窗裡操作它，`tests/keys.sh` 在 macOS 上用真的按鍵（⌘P、⌘S、⌘/、⌘Z、⌘W、⌘Q）。沒有測過的：macOS 上的中文輸入法。

- **畫面**：`textarea` 的字是透明的，底下疊一層上了顏色的字，所以游標、選取、復原和輸入法都是系統原來的。
- **速度**：打一個字時，程式比出哪幾行變了，只重畫那幾行。打開檔案時先畫沒有顏色的字，再一次 100 行上色。
- **不弄丟內容**：`Doc.lines` 是最後一次看到的內容，存檔和草稿都從它來。沒存檔的內容每半秒寫進資料夾裡的 `.editor-drafts/`（有自己的 `.gitignore`），關閉視窗前再寫一次，下次打開時接回來。存檔成功後才刪掉草稿。
- **別的程式改了同一個檔案**：每兩秒看一次目前的檔案。這裡沒有改過就重新載入，改過就問要用哪一個版本。存檔時也會再比一次。

在開發用的 Linux 機器上（沒有顯示卡），從打字到畫好：140 行的檔案約 10 毫秒，1000 行約 40 毫秒，5000 行約 130 毫秒。大檔案的時間大部分花在 WebView 的 `textarea`。

## 進度

- [x] 0.1：顯示 HTML + CSS、檔案與 http(s)、連結、上一頁／下一頁
- [x] 0.2：網頁裡的 Lee、事件、狀態、沙箱
- [x] 0.3：計時器、鍵盤、範例、視窗測試
- [x] 0.4：`--folder`、`apps/editor`
- [ ] 表單用 GET 送出、書籤
- [ ] `fetch`：網頁程式向自己的網站要資料
- [ ] macOS 的 `sandbox-exec`，當作第二層保護
- [ ] 目前是一個視窗一頁；分頁

0.3 測試過的環境：GitHub Actions 的 macOS（`build.sh`、`lee test`、`tests/ui.sh` 的 7 個視窗測試）和 Linux 的虛擬螢幕（同樣的測試，用改過連結參數的 leegui）。https 只在 Linux 上手動開過一個純文字網址。沒有人用過的部分：長時間瀏覽真實網站、macOS 上的中文輸入法。
