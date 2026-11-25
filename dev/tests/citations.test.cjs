const {test}=require('node:test');const assert=require('node:assert/strict');require('../../assets/stage/inline-editor.js');
const {tokens,blocks}=LecternInline;
test('citations retain exact Unicode source ranges and compound keys',()=>{
 const source='Café \\cite{smith2024, μ2024} **and \\cite{book}**';const t=tokens(source);const cite=t.find(t=>t.type==='cite');assert.equal(source.slice(cite.start,cite.end),'\\cite{smith2024, μ2024}');assert.deepEqual(cite.keys,['smith2024','μ2024']);assert.equal(t.find(t=>t.type==='**').children.find(t=>t.type==='cite').keys[0],'book');
});
test('escaped citations code math and malformed commands remain outside citation tokens',()=>{
 const source='`\\cite{code}` $\\cite{math}$ \\\\cite{escaped} \\cite{bad key} \\cite{}';const t=tokens(source);assert.equal(t.filter(t=>t.type==='cite').length,0);assert.equal(t[0].type,'`');assert.equal(t.find(t=>t.type==='$').children[0].text,'\\cite{math}');assert.equal(blocks('```\n\\cite{key}\n```')[0].type,'code-block');
});
require('../../assets/stage/math.js');
test('reference fitting stays recoverable in editor and rejects unfit export',()=>{
 const list={style:{fontSize:'22px'}};const frame={querySelector:()=>list,clientHeight:100,clientWidth:300,scrollWidth:200,get scrollHeight(){return 500;}};const slide={querySelectorAll:()=>[frame]};assert.equal(LecternFitReferences(slide),false);assert.equal(list.style.fontSize,'10px');assert.throws(()=>LecternFitReferences(slide,true),/References do not fit/);
});
test('reference fitting finds a readable bound after fonts settle',()=>{
 const list={style:{fontSize:'22px'}};const frame={querySelector:()=>list,clientHeight:200,clientWidth:300,scrollWidth:200,get scrollHeight(){return parseFloat(list.style.fontSize)*10;}};assert.equal(LecternFitReferences({querySelectorAll:()=>[frame]},true),true);assert.equal(list.style.fontSize,'20px');
});
