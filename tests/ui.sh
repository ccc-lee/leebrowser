#!/bin/sh
# Drives the built browser in a real window: `sh tests/ui.sh [NAME...]`, after `sh build.sh`.
# tests/ui/NAME.js runs in the window (leegui's LEEGUI_TEST_JS) on the page its first line names and reports
# one line, which must be the one in its second. `p` is the drawn page, `$` finds something in it.
# With `--folder @` in the first line, @ is a new folder: the lines `// $ command` prepare it, `// & command`
# runs there beside the browser, and what `// > command` prints after it is added to the report.
cd "$(dirname "$0")/.."
bin="${LEEBROWSER:-./build/leebrowser}"
prelude='const p = document.getElementById("page").shadowRoot, $ = id => p.getElementById(id), sleep = leeguiSleep;
const until = async f => { for (let i = 0; i < 100 && !f(); i++) await sleep(100); await sleep(100); };
const goto = async to => { p.innerHTML = ""; await leeCall("open", to); };
const bad = () => document.getElementById("note").textContent;
const press = (key, more) => (p.activeElement ?? p.querySelector("lee-body")).dispatchEvent(new KeyboardEvent("keydown",
  { key, bubbles: true, composed: true, cancelable: true, ...more }));
const mod = (key, more) => press(key, { [/Mac/.test(navigator.platform) ? "metaKey" : "ctrlKey"]: true, ...more });
const insert = s => document.execCommand("insertText", false, s);
const keys = s => { if (held) for (const c of s) press(c); else insert(s); };   // right after a key that the page took, too
const ready = async () => { await until(() => inSite || p.querySelector("lee-body")); await sleep(200);
  await until(() => !document.getElementById("page").className); };
setTimeout(() => leeguiTestDone("too long"), 90000);
await ready();'
python3 -m http.server 8731 --bind 127.0.0.1 >/dev/null 2>&1 & server=$!
trap 'kill $server; rm -rf "$work"' EXIT
fail=0
for js in ${*:-tests/ui/*.js}; do
  name=$(basename "$js" .js); js=tests/ui/$name.js; work=$(mktemp -d)
  part() { sed -n "s|^// $1 ||p" "$js"; }
  before=$(part '\$'); beside=$(part '&'); after=$(part '>')
  (cd "$work" && eval "$before")
  (cd "$work" && eval "$beside") >/dev/null 2>&1 &
  page=$(sed -n '1s|^// ||p' "$js" | sed "s|@|$work|"); expected=$(sed -n '2s|^// ||p' "$js")
  # shellcheck disable=SC2086 # the page can come with --folder
  actual=$(LEEGUI_TEST_JS="$prelude { $(sed 1,2d "$js")
}" "$bin" $page 2>/dev/null | sed -n 's/^test: //p')$(
    cd "$work" && eval "$after")
  if [ "$actual" = "$expected" ]; then echo "$name: ok"
  else echo "$name: FAILED"; echo "  expected: $expected"; echo "  actual:   $actual"; fail=1; fi
  rm -rf "$work"
done
exit $fail
