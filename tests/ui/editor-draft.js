// --folder @ apps/editor/index.html
// disk: mine | mine! ● | saved ✕ | mine! draft: mine!?
// $ printf mine > a.txt
// & while ! grep -q '!' .editor-drafts/a.txt; do sleep .1; done; sleep .2; cp a.txt then.txt
// > printf ' | %s draft: %s' "$(cat a.txt)" "$(sed 1d .editor-drafts/a.txt)"
const open = async path => { mod('p'); keys(path); await until(() => $('items').textContent.includes(path)); press('Enter');
  await until(() => $('kind').textContent.endsWith(path)); await sleep(300); };
await until(() => $('tree').textContent.includes('a.txt'));
await open('a.txt'); p.activeElement.setSelectionRange(4, 4); insert('!'); await sleep(50);
tell('reload'); await sleep(1500); await ready();                // not saved: the draft brings it back
await until(() => $('tabs').textContent.includes('a.txt'));
const back = p.querySelector('textarea').value + ' ' + $('tabs').textContent.trim().slice(-1);
await open('then.txt'); const disk = p.activeElement.value;
await open('a.txt'); mod('s'); await until(() => $('note').textContent.includes('存好了')); await sleep(300);
const saved = $('tabs').textContent.trim()[5];
p.activeElement.setSelectionRange(5, 5); insert('?'); await sleep(100);  // then closed: `unload` keeps it
leeguiTestDone(`disk: ${disk} | ${back} | saved ${saved}${bad()}`);
