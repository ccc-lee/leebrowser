// http://127.0.0.1:8799/
// Cannot open this page: true | then a page: site
// WebKitGTK shows an error page of its own.
for (let i = 0; mac && i < 120 && !bad(); i++) await sleep(100);
const why = bad();
await leeCall('open', 'http://127.0.0.1:8731/tests/ui/site.html'); await until(() => document.title === 'site');
leeguiTestDone(`Cannot open this page: ${!mac || why.startsWith('Cannot open this page: curl') || [why, document.getElementById('address').value]} | then a page: ${document.title}`);
