// Run with node locales/check.cjs. No packages required.
const { readFileSync, readdirSync } = require('node:fs');
const { join } = require('node:path');
const assert = require('node:assert/strict');
const read = file => readFileSync(join(__dirname,file),'utf8');
const en = JSON.parse(read('en.json'));
const slots = s => s.match(/\{[^{}]*\}/g)?.sort() ?? [];
for (const file of readdirSync(__dirname).filter(n=>n.endsWith('.json'))) {
  const d = JSON.parse(read(file));
  assert.deepEqual(Object.keys(d).sort(), Object.keys(en).sort(), file);
  for (const [k,v] of Object.entries(d)) {
    assert.ok(typeof v === 'string' && v.trim(), k);
    assert.deepEqual(slots(v), slots(en[k]), k);
    if(file==='en.json' && k!=='language.self') assert.doesNotMatch(v,/\p{Script=Cyrillic}/u,k);
  }
}
for(const dir of ['src','ui']) for(const f of readdirSync(join(__dirname,'..',dir)).filter(x=>/\.(rs|html|js|css)$/.test(x))){
  const s=read('../'+dir+'/'+f);
  assert.doesNotMatch(s,/\p{Script=Cyrillic}/u,f);
  for (const [,k] of s.matchAll(/(?:\b(?:tr|t)\(|data-(?:t|aria)=)["']([^"']+)["']/g))
    assert.ok(Object.hasOwn(en,k),f+' '+k);
}
console.log(Object.keys(en).length+' translation keys checked');
