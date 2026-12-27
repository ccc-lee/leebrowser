// http://127.0.0.1:8731/tests/ui/both.html
// done: 1,2,42,50,150,300 | lee: no such handler: nothing | file: done: 1,2,42,50,150,300 | lee: no such handler: nothing
await until(() => document.title.startsWith('done')); const web = document.title; document.title = '';
await leeCall('open', 'tests/ui/both.html');
await until(() => document.title.startsWith('done') && document.getElementById('address').value.startsWith('file:'));
leeguiTestDone(`${web} | file: ${document.title}${bad()}`);
