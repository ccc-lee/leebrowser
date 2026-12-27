// --folder @ apps/editor/index.html
// 2000 lines | replaced: 1999, rows: true, colours: true | undone: true, rows: true | saved: 1999
// $ i=0; while [ $i -lt 2000 ]; do echo "def f$i := \"string\" -- comment"; i=$((i+1)); done > big.lee; sed -i.bak '7s/string/other/' big.lee
// > printf ' | saved: %s' $(grep -c TEXT big.lee)
const rows = () => [...($('p1')?.children ?? [])].map(r => r.textContent).join('\n') === $('t1').value, coloured = () => !!$('p1')?.children[1999]?.querySelector('i.c');
const all = () => [...$('find').querySelectorAll('button')].at(-2).click();
await until(() => $('tree').textContent.includes('big.lee'));
mod('p'); keys('big.lee'); await until(() => $('items').textContent.includes('big.lee')); press('Enter'); await until(coloured);
const t = $('t1'), was = t.value, out = [t.value.split('\n').length - 1 + ' lines'];
mod('f'); keys('string'); await sleep(500); $('r').value = 'TEXT'; all();
await until(() => $('count').textContent.includes('取代了') && rows() && coloured());
out.push(`replaced: ${t.value.split('TEXT').length - 1}, rows: ${rows()}, colours: ${coloured()}`);
press('Escape'); await sleep(300); mod('z'); await until(() => rows() && coloured());
out.push(`undone: ${t.value === was}, rows: ${rows()}`);
mod('f'); await sleep(300); all(); await until(() => t.value.includes('TEXT') && rows()); mod('s'); await until(() => $('note').textContent.includes('存好了'));
leeguiTestDone(out.join(' | ') + bad());
