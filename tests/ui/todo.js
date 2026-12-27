// examples/todo.html
// 看懂這一頁的 Lee 程式,打開 leebrowser,<img src=x onerror=alert(1)> | 還有 2 項 | 還有 1 項 | 1
const items = () => [...p.querySelectorAll('li span')].map(s => s.textContent).join();
$('new').value = '<img src=x onerror=alert(1)>';
p.querySelector('form').requestSubmit(); await sleep(400);
const all = items(), left = $('left').textContent;
p.querySelector('li input').click(); await sleep(400);
const less = $('left').textContent;
p.querySelector('li button').click(); await sleep(400);
p.querySelector('li button').click(); await sleep(400);
leeguiTestDone(`${all} | ${left} | ${less} | ${p.querySelectorAll('li').length}${bad()}`);
