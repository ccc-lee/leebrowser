// --folder @ examples/index.html
// folder shown: true false | no folder: start the browser with --folder DIR PAGE
// $ echo hello > a.txt
const shown = () => document.getElementById('folder').textContent !== '';
const first = shown();
await goto('tests/ui/files.html'); await ready(); await until(() => $('out').textContent);
leeguiTestDone(`folder shown: ${first} ${shown()} | ${$('out').textContent.split(' ../')[0].replace('a.txt=', '')}${bad()}`);
