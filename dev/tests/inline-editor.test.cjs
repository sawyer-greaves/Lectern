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
test('math tokens retain source positions and treat code, escapes and double dollars literally',()=>{
  const parts=tokens('a $x*y$ and `cost $5$`');
  assert.equal(parts[1].type,'$'); assert.equal(parts[1].start,2); assert.equal(parts[1].end,7);
  assert.equal(parts[1].children[0].text,'x*y'); assert.equal(parts.at(-1).type,'`');
  assert.equal(tokens('$$x$$').length,1); assert.equal(tokens('$line\nbreak$').length,1);
  assert.ok(!tokens('cost \\$10').some(part=>part.type==='$'));
  assert.equal(tokens('cost \\$10').map(part=>part.text).join(''),'cost $10');
  assert.equal(tokens('$x \\$ y$')[0].children[0].text,'x \\$ y');
});

test('emphasis delimiters inside math do not close the surrounding Markdown span',()=>{
  const parts=tokens('*Value $x*y$ here*');
  assert.equal(parts[0].type,'*'); assert.equal(parts[0].end,'*Value $x*y$ here*'.length);
  assert.equal(parts[0].children[1].type,'$');
  assert.equal(tokens('**Value $x**y$ here**')[0].children[1].children[0].text,'x**y');
});

test('arrow navigation enters math from either side and walks editable source',()=>{
  const {mathArrow} = globalThis.LecternInline;
  const source='before $x^2$ after', start=source.indexOf('$'), end=source.lastIndexOf('$')+1;
  assert.equal(mathArrow(source,start,false),start+1);
  assert.equal(mathArrow(source,end,true),end-1);
  assert.equal(mathArrow(source,start+1,false),start+2);
  assert.equal(mathArrow(source,end-1,true),end-2);
  assert.equal(mathArrow(source,0,false),null);
  assert.equal(mathArrow('**$x$**',2,false),3);
});

test('rich blocks retain UTF-16 ranges and protect code dollars from math',()=>{
  const {blocks,expressions}=globalThis.LecternInline;
  const source='é\n```js\n$x$ <tag>\n```\n$$\nx &= 1\ny &= 2\n$$\n- root\n  - child';
  const parsed=blocks(source);
  const code=parsed.find(x=>x.type==='code-block'), math=parsed.find(x=>x.type==='display-math');
  assert.equal(source.slice(code.contentStart,code.contentEnd),'$x$ <tag>');
  assert.equal(source.slice(math.contentStart,math.contentEnd),'x &= 1\ny &= 2');
  assert.deepEqual(expressions(source),[{source:'x &= 1\ny &= 2',offset:math.contentStart}]);
  assert.equal(parsed.at(-1).depth,1);
});
test('block formatting and indentation preserve Unicode source and selections',()=>{
  const {toggle,indent}=globalThis.LecternInline;
  const next=toggle('é x',2,3,'$$');
  assert.equal(next.source,'é \n$$\nx\n$$');assert.equal(next.source.slice(next.a,next.b),'x');
  const code=toggle('a\nb',0,3,'`');assert.equal(code.source,'```\na\nb\n```');
  assert.equal(indent('- root\n- child',7,14).source,'- root\n  - child');
  assert.equal(indent('- root\n  - child',9,16,true).source,'- root\n- child');
  assert.equal(indent('é',1,1).source,'é  ');
  assert.equal(indent('```\na\n```',5,5).source,'```\na\t\n```');
});
