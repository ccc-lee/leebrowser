// examples/convert.html
// 212.0 | -40.0 | 99.5 | ?
const type = async (id, s) => { $(id).value = s; $(id).dispatchEvent(new InputEvent('input', { bubbles: true })); await sleep(300); };
await type('c', '100'); const f = $('f').value;
await type('f', '-40'); const c = $('c').value;
await type("c", "37.5"); const g = $("f").value;
await type("c", "x");
leeguiTestDone(`${f} | ${c} | ${g} | ${$("f").value}${bad()}`);
