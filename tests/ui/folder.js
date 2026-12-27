// --folder @ tests/ui/files.html
// a.txt=hello ../a.txt=this path is not allowed link/hosts=symbolic links are not followed | 1 image without address, still here: true true
// $ echo hello | tr -d '\n' > a.txt; ln -s /etc link
await until(() => $('x').firstChild);
const img = p.querySelectorAll('img:not([src])').length;
$('web').click(); $('web2').click(); await sleep(800);
leeguiTestDone(`${$('out').textContent}| ${img} image without address, still here: ${!!$('out')} ${!$('here')}${bad()}`);
