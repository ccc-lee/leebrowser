#!/bin/sh
# macOS: real key presses, which tests/ui.sh cannot make. Types into the editor through System Events, so nothing
# else may be used meanwhile, and the terminal needs the Accessibility permission. `sh tests/keys.sh`
cd "$(dirname "$0")/.."
work=$(mktemp -d); touch "$work/a.lee"
./build/leebrowser --folder "$work" apps/editor/index.html & pid=$!
trap 'kill $pid 2>/dev/null; rm -rf "$work"' EXIT
sleep 12
keys() { osascript -e "tell application \"System Events\"" -e "set frontmost of (first process whose unix id is $pid) to true" -e "$1" -e "end tell"; sleep 1; }
cmd() { keys "keystroke \"$1\" using command down"; }
fail=0
check() { if [ "$(cat "$work/a.lee")" = "$2" ]; then echo "$1: ok"; else echo "$1: FAILED: $(cat "$work/a.lee")"; fail=1; fi; }
keys 'keystroke "p" using command down
keystroke "a.lee"
delay 1
key code 36'
keys 'keystroke "def f :="
key code 36
keystroke "\"x\" -- y"'
cmd s; check "typing, with an indented line" 'def f :=
  "x" -- y'
keys 'key code 36
keystroke "z"'
cmd /; cmd s; check "a comment" 'def f :=
  "x" -- y
  -- z'
cmd z; cmd s; check "undo" 'def f :=
  "x" -- y
  z'
cmd w; if kill -0 $pid 2>/dev/null; then echo "⌘W closes the tab: ok"; else echo "⌘W: FAILED: it closed the window"; exit 1; fi
keys 'keystroke "p" using command down
keystroke "a.lee"
delay 1
key code 36'
keys 'keystroke "draft "'
cmd q; sleep 1
draft=$(sed 1d "$work/.editor-drafts/a.lee" | head -1)
if [ "$draft" = "draft def f :=" ]; then echo "a draft after ⌘Q: ok"; else echo "a draft after ⌘Q: FAILED: $draft"; fail=1; fi
exit $fail
