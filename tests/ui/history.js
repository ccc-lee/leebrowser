// examples/index.html
// Counter > leebrowser > Counter > true | site: site > second > site > leebrowser > site | shell empty: true
const title = () => document.title, bar = id => document.getElementById(id);
p.querySelector('a').click(); await until(() => $('n')); const a = p.querySelector('h1').textContent;
bar('back').click(); await until(() => p.querySelector('header')); const b = title();
bar('forward').click(); await until(() => $('n')); const c = p.querySelector('h1').textContent;
await goto('/no/such/page.html'); await until(() => p.querySelector("lee-body"));
const d = p.textContent.includes("No such file");
bar('back').click(); await until(() => $('n')); bar('back').click(); await until(() => p.querySelector('header'));
// The view for sites has a history of its own, which is one step in ours.
const seen = [], at = async (t, url) => { await until(() => title() === t && bar('address').value.includes(url)); seen.push(title()); };
await leeCall('open', 'http://127.0.0.1:8731/tests/ui/site.html'); await at('site', 'site.html');
const empty = !p.querySelector('lee-body');
await leeCall('open', 'http://127.0.0.1:8731/tests/ui/second.html'); await at('second', 'second.html');
bar('back').click(); await at('site', 'site.html');
bar('back').click(); await at('leebrowser', 'index.html');
bar('forward').click(); await at('site', 'site.html');
leeguiTestDone(`${a} > ${b} > ${c} > ${d} | site: ${seen.join(' > ')} | shell empty: ${empty}`);
