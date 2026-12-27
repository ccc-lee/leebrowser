// http://127.0.0.1:8731/tests/ui/hostile.html
// got: nothing | lee ran | /tests/ui/hostile.html | address: true | note: 
await until(() => document.title.startsWith('got'));
leeguiTestDone(`${document.title} | address: ${document.getElementById('address').value.endsWith('/hostile.html')} | note: ${bad()}`);
