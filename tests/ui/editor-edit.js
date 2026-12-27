// --folder @ apps/editor/index.html
// def f :=|  let 中文 := "😀x"|  g 1 | Main.lee ● > ✕ | 第 3 行，第 6 欄 | k f / k s | 4 rows | undo: true | a.lee:3 crlf:3 +x drafts:0
// $ mkdir src; printf 'def f :=\r\n' > src/Main.lee; chmod +x src/Main.lee
// > printf ' | a.lee:%s crlf:%s %s drafts:%s' $(grep -c '' src/Main.lee) $(grep -c "$(printf '\r')" src/Main.lee) $(test -x src/Main.lee && echo +x) $(ls .editor-drafts 2>/dev/null | wc -l)
const button = (box, path) => [...$(box).querySelectorAll('button')].find(b => b.dataset.value === path);
await until(() => button('tree', 'src')); button('tree', 'src').click();
await until(() => button('tree', 'src/Main.lee')); button('tree', 'src/Main.lee').click();
await until(() => p.querySelector('textarea'));
const t = p.querySelector('textarea');
t.setSelectionRange(8, 8);
document.execCommand('insertLineBreak'); await sleep(300);          // indented, since the line ends with :=
insert('let 中文 := "😀"'); await sleep(200);
t.setSelectionRange(t.value.length - 2, t.value.length - 2); insert('x'); await sleep(200);
t.setSelectionRange(t.value.length - 1, t.value.length - 1);
document.execCommand('insertLineBreak'); await sleep(300); insert('g 1'); await sleep(300);
const text = t.value.trimEnd().replaceAll('\n', '|'), before = $('tabs').textContent.trim();
const classes = [...$('p1').children].slice(0, 2).map(r => [...r.querySelectorAll('i')].map(i => i.className).join(' '));
mod('s'); await until(() => $('note').textContent.includes('存好了')); await sleep(300);
const place = $('place').textContent, same = [...$('p1').children].map(r => r.textContent).join('\n') === t.value;
const now = t.value; t.setSelectionRange(0, 0); insert('!'); await sleep(200); document.execCommand('undo'); await sleep(200);
mod('s'); await sleep(500);
leeguiTestDone(`${text} | ${before.replace('●', ' ●')} > ${$('tabs').textContent.slice(-1)} | ${place} | ${classes.join(' / ')} | ` +
  `${same ? $('p1').children.length : 'other'} rows | undo: ${t.value === now}${bad()}`);
