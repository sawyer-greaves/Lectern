const {test} = require('node:test');
const assert = require('node:assert/strict');
require('../../assets/stage/inline-editor.js');
const {tokens,toggle,visibleOffset} = globalThis.LecternInline;
test('tokens preserve source offsets through nested emphasis and literal HTML',()=>{
  const source = 'a ***bold*** and `<img>`';
  const parts = tokens(source);
  assert.equal(parts[1].type,'***'); assert.equal(parts[1].start,2); assert.equal(parts[1].end,12);
  assert.equal(parts[1].children[0].text,'bold');
  assert.equal(parts.at(-1).children[0].text,'<img>');
});
test('shortcuts combine, toggle and preserve Unicode selections',()=>{
  let value = toggle('café 数学',5,7,'**'); assert.equal(value.source,'café **数学**');
  value = toggle(value.source,value.a,value.b,'*'); assert.equal(value.source,'café ***数学***');
  value = toggle(value.source,value.a,value.b,'*'); assert.equal(value.source,'café **数学**');
});
test('visible offsets map back to Markdown and bounded recursion stays literal',()=>{
  assert.equal(visibleOffset('**bold** end',0),2);
  assert.equal(visibleOffset('**bold** end',5),9);
  assert.equal(visibleOffset('- [ ] task',1),6);
  assert.equal(tokens('unclosed **marker').map(part=>part.text).join(''),'unclosed **marker');
});
