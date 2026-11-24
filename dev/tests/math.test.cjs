const {test} = require('node:test');
const assert = require('node:assert/strict');
const katex = require('../../assets/vendor/katex/katex.min.js');
globalThis.katex = {...katex,render(source,target,options) { target.html = katex.renderToString(source,options); }};
require('../../assets/stage/math.js');
const math = globalThis.LecternMath;
function target() { return {classList:{add(){},remove(){}},setAttribute(){},removeAttribute(){},dataset:{}}; }
test('bundled KaTeX renders custom parameter macros in inline and display modes',()=>{
  for (const display of [false,true]) {
    const node=target(); assert.equal(math.render(node,'\\vect{x} \\in \\R',{'\\vect':'\\mathbf{#1}','\\R':'\\mathbb{R}'},display),null);
    assert.match(node.html,/katex-mathml/); assert.equal(node.html.includes('katex-display'),display);
  }
});
test('bad, recursive and untrusted equations fail locally and the next equation still renders',()=>{
  for (const source of ['\\frac{','\\unknown','\\loop','\\href{https://example.com}{x}']) {
    const node=target();
    // Untrusted href is rendered as unsupported text by KaTeX; it must never create a link.
    const result=math.render(node,source,{'\\loop':'\\loop'},true);
    if (source.startsWith('\\href')) assert.doesNotMatch(node.html || '',/<a\b|href=/);
    else { assert.ok(result); assert.ok(result.length<=200); assert.match(node.textContent,/^Equation:/); }
    assert.equal(math.render(target(),'x^2',{},false),null);
  }
});
test('macro mutations stay isolated and bounded',()=>{
  const macros={'\\R':'x'};
  math.render(target(),'\\gdef\\R{y} \\R',macros,false);
  assert.deepEqual(macros,{'\\R':'x'});
  assert.equal(math.options({},false).maxExpand,1000); assert.equal(math.options({},false).trust,false);
});

test('standard R is built in while custom commands stay scoped to their presentation',()=>{
  assert.equal(math.render(target(),'\\R',{},false),null);
  assert.equal(math.render(target(),'\\lecternLocal',{'\\lecternLocal':'x^2'},false),null);
  assert.ok(math.render(target(),'\\lecternLocal',{},false));
});
test('rich display lines typeset as aligned math while explicit environments stay authored',()=>{
  assert.equal(math.displaySource('x &= 1\ny &= 2'),'\\begin{aligned}x &= 1\\\\\ny &= 2\\end{aligned}');
  assert.equal(math.render(target(),math.displaySource('x &= 1\ny &= 2'),{},true),null);
  const authored='\\begin{aligned}x&=1\\\\y&=2\\end{aligned}';
  assert.equal(math.displaySource(authored),authored);
});
