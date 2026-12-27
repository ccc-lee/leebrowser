// examples/index.html
// Counter > leebrowser > Counter > true | localhost page | file link: 目前
const title = () => document.title, bar = id => document.getElementById(id);
p.querySelector('a').click(); await until(() => $('n')); const a = p.querySelector('h1').textContent;
bar('back').click(); await until(() => p.querySelector('header')); const b = title();
bar('forward').click(); await until(() => $('n')); const c = p.querySelector('h1').textContent;
await goto('/no/such/page.html'); await until(() => p.querySelector("lee-body"));
const d = p.textContent.includes("No such file");
await goto('http://127.0.0.1:8731/tests/ui/site.html'); await until(() => p.querySelector('#here'));
const e = $('here').textContent;
p.querySelector('#file').click(); await sleep(500);
leeguiTestDone(`${a} > ${b} > ${c} > ${d} | ${e} | file link: ${$('here') ? '目前' : 'opened!'}`);
