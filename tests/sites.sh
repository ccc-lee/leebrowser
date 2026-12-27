#!/bin/sh
# Opens real websites, one after the other: `sh tests/sites.sh DIR [ADDRESS...]`, on macOS, after `sh build.sh`.
# For each one: a line with what the page says about itself 12 s after it appeared, and a picture of the screen in DIR.
cd "$(dirname "$0")/.."
out=${1:?where to}; shift; mkdir -p "$out"
export LEEGUI_TEST_VIEW_JS='setTimeout(async () => {
  const wait = ms => new Promise(r => setTimeout(r, ms)), shown = [...document.images].filter(i => i.getClientRects().length && i.complete);
  const v = [...document.querySelectorAll("video")].sort((a, b) => b.readyState - a.readyState)[0];
  if (v) { v.muted = true; await Promise.race([v.play(), wait(3000)]).catch(() => {}); await wait(2000); }
  document.title = "S:" + JSON.stringify({ title: document.title, text: document.body.innerText.length,
    images: shown.filter(i => i.naturalWidth).length + "/" + shown.length, wide: document.documentElement.scrollWidth + "/" + innerWidth,
    sheets: document.styleSheets.length, cookies: document.cookie.length > 0, start: document.body.innerText.slice(0, 80),
    video: v ? v.currentTime.toFixed(1) + " s, " + (v.error?.message ?? document.querySelector(".ytp-error")?.innerText ?? "no error") : undefined });
}, 12000)'
export LEEGUI_TEST_JS='for (let i = 0; i < 250 && !document.title.startsWith("S:"); i++) await leeguiSleep(100);
leeguiTestDone(document.getElementById("address").value + " " + document.title + " " + document.getElementById("note").textContent);'
for url in "$@"; do
  name=$(echo "$url" | sed 's|https*://||; s|[^A-Za-z0-9.]|_|g' | cut -c1-40)
  (sleep 11; screencapture -x -t jpg "$out/$name.jpg") &
  echo "$url => $(./build/leebrowser "$url" 2>/dev/null | sed -n 's/^test: //p')" | tee -a "$out/sites.txt"
  wait
done
