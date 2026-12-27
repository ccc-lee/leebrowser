#!/bin/sh
# Opens real websites, one after the other: `sh tests/sites.sh DIR [ADDRESS...]`, on macOS, after `sh build.sh`.
# For each one: a line with what the page says about itself 10 s after it loaded, and a picture of the screen in DIR.
cd "$(dirname "$0")/.."
out=${1:?where to}; shift; mkdir -p "$out"
export LEEGUI_TEST_VIEW_JS='setTimeout(async () => {
  const v = document.querySelector("video"), imgs = [...document.images].filter(i => i.getClientRects().length && i.complete);
  if (v) { v.muted = true; await Promise.race([v.play(), new Promise(r => setTimeout(r, 1500))]).catch(() => {}); }
  await new Promise(r => setTimeout(r, 1500));
  document.title = "S:" + JSON.stringify({ title: document.title, text: document.body.innerText.length,
    images: imgs.filter(i => i.naturalWidth).length + "/" + imgs.length, video: v ? v.currentTime.toFixed(1) + "s of " + v.duration : undefined,
    cookies: document.cookie.length > 0, storage: (() => { try { return !!localStorage } catch { return false } })() });
}, 10000), 1'
export LEEGUI_TEST_JS='for (let i = 0; i < 280 && !document.title.startsWith("S:"); i++) await leeguiSleep(100);
await leeguiSleep(300);
leeguiTestDone(document.getElementById("address").value + " " + document.title + " " + document.getElementById("note").textContent);'
for url in "$@"; do
  name=$(echo "$url" | sed 's|https*://||; s|[^A-Za-z0-9.]|_|g' | cut -c1-40)
  (sleep 12; screencapture -x -t jpg "$out/$name.jpg") &
  echo "$url => $(./build/leebrowser "$url" 2>&1 | sed -n 's/^test: //p')" | tee -a "$out/sites.txt"
  wait
done
