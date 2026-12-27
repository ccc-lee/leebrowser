// examples/counter.html
// 12 | 0
const [one, ten, reset] = p.querySelectorAll('button');
one.click(); ten.click(); one.click();
await until(() => $('n').textContent === '12');
const sum = $('n').textContent;
reset.click(); await sleep(300);
leeguiTestDone(`${sum} | ${$('n').textContent}${bad()}`);
