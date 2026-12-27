#!/bin/sh
# Drives the built browser in a real window: `sh tests/ui.sh [NAME...]`, after `sh build.sh`.
# tests/ui/NAME.js runs in the window (leegui's LEEGUI_TEST_JS) on the page its first line names and reports
# one line, which must be the one in its second. `p` is the drawn page, `$` finds something in it.
cd "$(dirname "$0")/.."
bin="${LEEBROWSER:-./build/leebrowser}"
prelude='const p = document.getElementById("page").shadowRoot, $ = id => p.getElementById(id), sleep = leeguiSleep;
const until = async f => { for (let i = 0; i < 100 && !f(); i++) await sleep(100); await sleep(100); };
const goto = async to => { p.innerHTML = ""; await leeCall("open", to); };
const bad = () => document.getElementById("note").textContent;
await until(() => p.querySelector("lee-body")); await sleep(200);
await until(() => !document.getElementById("page").className);'
python3 -m http.server 8731 --bind 127.0.0.1 >/dev/null 2>&1 & server=$!
trap 'kill $server' EXIT
fail=0
for js in ${*:-tests/ui/*.js}; do
  name=$(basename "$js" .js); js=tests/ui/$name.js
  page=$(sed -n '1s|^// ||p' "$js"); expected=$(sed -n '2s|^// ||p' "$js")
  actual=$(LEEGUI_TEST_JS="$prelude $(sed 1,2d "$js")" "$bin" "$page" 2>/dev/null | sed -n 's/^test: //p')
  if [ "$actual" = "$expected" ]; then echo "$name: ok"
  else echo "$name: FAILED"; echo "  expected: $expected"; echo "  actual:   $actual"; fail=1; fi
done
exit $fail
