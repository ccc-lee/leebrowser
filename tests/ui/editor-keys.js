// --folder @ apps/editor/index.html
// comment: -- a,--   b,c | off: a,  b,c | down: c,a,  b | up: a,  b,c | copy: a,a,  b,c | cut: a,  b,c | tab:   a,  b,c | back: a,  b,c | undo 3: a,a,  b,c | undo all: a,  b,c | find: 2 5 | replaced: X,y X,z X | line 2 | symbol: 3 | folder: 3 | theme: light
// $ printf 'a\n  b\nc' > k.lee; printf 'foo\ny foo\nz Foo' > f.txt; printf 'x\ny\ndef here := 1\n' > s.lee
const out = [], text = () => p.activeElement.value.replaceAll('\n', ','), rest = () => sleep(250);
const pick = async (start, s, want) => { if (start) start(); keys(s); await until(() => $('items').textContent.includes(want)); press('Enter'); await rest(); };
const open = async f => { await pick(() => mod('p'), f, f); await until(() => $('kind').textContent.endsWith(f) && p.activeElement?.localName === 'textarea'); await rest(); };
const line = () => $('place').textContent.match(/\d+/)[0];
await until(() => $('tree').textContent.includes('k.lee'));
await open('k.lee'); const t = p.activeElement, start = text();
t.setSelectionRange(0, 5); mod('/'); await rest(); out.push('comment: ' + text());
mod('/'); await rest(); out.push('off: ' + text());
press('ArrowDown', { altKey: true }); await rest(); out.push('down: ' + text());
press('ArrowUp', { altKey: true }); await rest(); out.push('up: ' + text());
t.setSelectionRange(0, 0); press('ArrowDown', { altKey: true, shiftKey: true }); await rest(); out.push('copy: ' + text());
mod('K', { shiftKey: true }); await rest(); out.push('cut: ' + text());
t.setSelectionRange(0, 0); press('Tab'); await rest(); out.push('tab: ' + text());
press('Tab', { shiftKey: true }); await rest(); out.push('back: ' + text());
const undo = async () => { mod('z'); document.execCommand('undo'); await sleep(100); };
await undo(); await undo(); await undo(); out.push('undo 3: ' + text());
for (let i = 0; i < 8; i++) await undo();
out.push('undo all: ' + text());
await open('f.txt'); mod('f'); keys('foo'); await rest(); press('Enter'); await rest();
const mark = p.querySelector('mark'); out.push(`find: ${$('count').textContent.match(/\d+/)[0]} ${mark.parentElement.textContent.length}`);
$('r').value = 'X'; [...$('find').querySelectorAll('button')].at(-2).click(); await rest(); press('Escape'); await rest(); out.push('replaced: ' + text());
await pick(() => mod('p'), ':2', '2'); out.push('line ' + line());
await open('s.lee'); await pick(() => mod('O', { shiftKey: true }), 'here', 'here'); out.push('symbol: ' + line());
mod('F', { shiftKey: true }); await until(() => p.activeElement?.id === 'what'); keys('Foo'); press('Enter'); await until(() => $('found').querySelector('button'));
$('found').querySelector('button').click(); await rest(); out.push('folder: ' + line());
await pick(() => mod('P', { shiftKey: true }), '淺色', '淺色'); out.push('theme: ' + $('app').className);
leeguiTestDone(out.join(' | ') + bad());
