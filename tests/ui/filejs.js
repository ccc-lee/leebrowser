// tests/ui/filejs.html
// shows: true | reads: nothing
await until(() => document.title.startsWith('shows'));
leeguiTestDone(document.title + bad());
