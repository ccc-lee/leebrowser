// --folder @ apps/editor/index.html
// reloaded: theirs1 | warned, not saved: theirs2 | taken: theirs2 ✕ | warned again | gone: warned | disk: theirs2yours!
// $ printf ours > a.txt
// & while sleep .1; [ -e "$PWD" ]; do for n in 1 2 3; do if [ -e go$n ] && ! [ -e done$n ]; then printf theirs$n > a.txt; touch done$n; fi; done; if [ -e go4 ] && ! [ -e done4 ]; then rm a.txt; touch done4; fi; done
// > printf ' | disk: %s' "$(cat a.txt)"
const text = () => p.activeElement.value, warned = () => !$('clash').hidden, saved = () => $('tabs').textContent.trim()[5];
const show = async () => { mod('p'); keys('a.txt'); await until(() => $('items').textContent.startsWith('a.txt')); press('Enter');
  await until(() => $('kind').textContent.endsWith('a.txt')); await sleep(300); };
const other = async n => { mod('n'); keys('go' + n); await until(() => $('items').textContent.includes('go' + n)); press('Enter');
  await until(() => $('kind').textContent.endsWith('go' + n)); await sleep(400); await show(); };
const click = name => p.querySelector(`#clash button:nth-of-type(${name})`).click();
await until(() => $('tree').textContent.includes('a.txt')); await show();
await other(1); await until(() => text() === 'theirs1'); const out = ['reloaded: ' + text()];
insert('mine '); await sleep(100); await other(2); await until(warned); mod('s'); await sleep(400);
await other('5'); out.push(`${warned() ? 'warned' : ''}, not saved: ${saved() === '●' ? 'theirs2' : ''}`);
click(2); await until(() => text() === 'theirs2'); out.push(`taken: ${text()} ${saved()}`);
insert('yours!'); await other(3); await until(warned); out.push(warned() ? 'warned again' : '');
click(1); await until(() => !warned()); await sleep(200);
await other(4); await until(warned); out.push(`gone: ${warned() ? 'warned' : ''}`);
click(1); await until(() => !warned()); await sleep(300);
leeguiTestDone(out.join(' | ') + bad());
