// tests/ui/evil.html
// nothing | done | b p img a form button | true | blue
await until(() => p.querySelector('b'));
p.querySelector('b').click(); $('x').click(); $('js')?.click(); $('b').click(); await sleep(500);
const tags = [...new Set([...p.querySelectorAll('lee-body *')].map(e => e.localName))];
const order = ['script', 'iframe', 'svg', 'b', 'p', 'img', 'a', 'form', 'button'].filter(t => tags.includes(t)).join(' ');
const visible = document.getElementById('bar').offsetHeight > 0 && document.getElementById('page').offsetHeight > 0;
leeguiTestDone(`${window.owned ?? 'nothing'} | ${$('x').textContent} | ${order} | ${visible} | ${$('x').style.color}${bad()}`);
