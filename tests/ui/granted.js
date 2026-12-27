// --folder @ tests/ui/granted.html
// hello | the page that has the folder gets no JavaScript: true true
// $ echo hello | tr -d '\n' > a.txt
await until(() => $('out').textContent);
leeguiTestDone(`${$('out').textContent} | the page that has the folder gets no JavaScript: ${!inSite} ${!window.owned}${bad()}`);
