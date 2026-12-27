// tests/ui/files.html
// no folder: start the browser with --folder DIR PAGE
await until(() => $('out').textContent);
leeguiTestDone($('out').textContent.split(' ../')[0].replace('a.txt=', '') + bad());
