// examples/snake.html
// 3 1 true
const cells = () => p.querySelectorAll('.s').length + ' ' + p.querySelectorAll('.f').length;
const press = key => document.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true }));
await until(() => $('score').textContent.includes('撞到了'));
press(' '); await sleep(300); const start = cells();
press('ArrowDown'); await until(() => $('score').textContent.includes('撞到了'));
const last = [...$('board').children].findLastIndex(e => e.className === 's');
leeguiTestDone(`${start} ${last >= 380}${bad()}`);
