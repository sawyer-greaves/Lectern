const {test}=require('node:test');const assert=require('node:assert/strict');const vm=require('node:vm');const fs=require('node:fs');
function setup(){
 class Node {
  constructor(classes=[],id){this.classes=new Set(classes);this.dataset={id};this.children=[];this.style={width:'1280px',setProperty:(k,v)=>this.style[k]=v};this.classList={contains:c=>this.classes.has(c),add:c=>this.classes.add(c)};}
  append(...nodes){this.children.push(...nodes)}replaceChildren(...nodes){this.children=nodes}querySelectorAll(){return this.children.filter(c=>c.classes.has('element'))}
  cloneNode(deep){const n=new Node([...this.classes],this.dataset.id);if(deep)n.children=this.children.map(c=>c.cloneNode(true));return n;}
 }
 const slide=new Node(['slide']);slide.append(new Node(['branding']),new Node(['element'],'text'),new Node(['element'],'html'),new Node(['element'],'video'));
 const slides=new Node(),head=new Node(),body=new Node(),root=new Node();const document={head,body,documentElement:root,fonts:{ready:Promise.resolve()},get images(){return []},querySelectorAll:()=>[slide],querySelector:()=>slides,createElement:()=>new Node()};
 const context={document,window:{exportReady:Promise.resolve()},getComputedStyle:n=>n.style,setTimeout:f=>f(),Set,Error,Promise};vm.createContext(context);vm.runInContext(fs.readFileSync('assets/export/pptx.js','utf8'),context);return {context,slides,slide,head};
}
test('PPTX layers keep requested source order, base branding and transparent overlays',async()=>{const {context,slides,slide}=setup();assert.equal(await context.lecternPptxLayers([{slide:0,objects:['text'],background:true},{slide:0,objects:['html'],background:false}]),2);await context.window.lecternPptxShow(0,2560,1440);assert.equal(slides.children[0].children.length,2);assert.equal(slides.children[0].style.transform,'scale(2)');await context.window.lecternPptxShow(1,2560,1440);assert.equal(slides.children[0].children.length,1);assert.equal(slides.children[0].children[0].dataset.id,'html');assert.ok(slides.children[0].classes.has('pptx-transparent'));assert.equal(slide.children.length,4);});
test('PPTX preparation rejects invalid plans and missing object IDs',async()=>{for(const plan of [{},[{slide:10,objects:[]}],[{slide:0,objects:['missing'],background:false}]]){const {context}=setup();await assert.rejects(context.lecternPptxLayers(plan));}});
