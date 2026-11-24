const {test}=require('node:test');const assert=require('node:assert/strict');
require('../../assets/stage/geometry.js');const G=globalThis.LecternGeometry;
test('pasteboard moves preserve size, cross each edge and stop at finite limits',()=>{
 const r=[80,90,400,200];assert.deepEqual(G.move(r,-200,-300,1280,720),[-120,-210,400,200]);
 assert.deepEqual(G.move(r,-1e8,1e8,1280,720),[-1280,1240,400,200]);assert.deepEqual(r,[80,90,400,200]);
});
test('resize crosses paper edges and constrains one proportional scale at pasteboard edges',()=>{
 assert.deepEqual(G.resize([1200,650,80,70],200,200,1280,720,false),[1200,650,280,270]);
 const r=G.resize([2400,1300,100,50],200,200,1280,720,true);assert.equal(r[2]/r[3],2);assert.equal(r[2],160);
 const tiny=G.resize([-1200,-700,800,400],-10000,-10000,1280,720,true);assert.equal(tiny[3],1);assert.equal(tiny[2],2);
});
test('all nine selected reference points snap independently to paper and object guides',()=>{
 for(let reference=0;reference<9;reference++){
  const fx=reference%3/2,fy=Math.floor(reference/3)/2;
  const rect=[640-100*fx+3,360-60*fy-4,100,60];
  const s=G.snap(rect,[],1280,720,reference,6);assert.deepEqual(s.rect,[640-100*fx,360-60*fy,100,60]);assert.equal(s.guides.length,2);
 }
 const o=G.snap([297,197,50,50],[[300,200,100,60]],1280,720,0,6);assert.deepEqual(o.rect,[300,200,50,50]);
 const far=[280,180,50,50];assert.deepEqual(G.snap(far,[[300,200,100,60]],1280,720,0,6).rect,far);
 // A candidate that would place the box beyond the pasteboard is ignored.
 assert.ok(G.snap([2490,0,70,40],[[2600,0,20,20]],1280,720,0,300).rect[0]<=2490);
});
test('snap threshold is screen based and overview keeps crop centered on the paper',()=>{
 assert.equal(G.snap([630,100,20,20],[],1280,720,0,6).rect[0],630);
 assert.equal(G.snap([630,100,20,20],[],1280,720,0,12).rect[0],640);
 const a=G.viewport(1000,700,1280,720,false),b=G.viewport(1000,700,1280,720,true);
 assert.ok(Math.abs(a.width/b.width-3)<1e-12);assert.equal(a.left+a.width/2,b.left+b.width/2);
});

test('ruler endpoints share tick coordinates and left labels end before graduations',()=>{
 const p={left:38,top:40,width:640,height:360};
 for(const f of [0,.25,.5,.75,1]){
  const x=G.rulerLabel('x',f,p),y=G.rulerLabel('y',f,p);
  assert.equal(x.x,38+f*640);assert.equal(x['text-anchor'],'middle');
  assert.equal(y.y,40+f*360);assert.equal(y['dominant-baseline'],'central');
  assert.equal(y['text-anchor'],'end');assert.ok(y.x<=p.left-15);
 }
});

test('ruler gutter reserves complete numerical labels at different stage sizes',()=>{
 for(const width of [250,320,480,640,1000,1400])for(const height of [300,700,1000])for(const overview of [false,true]){
  const p=G.viewport(width,height,1280,720,overview);
  const label=G.rulerLabel('y',.75,p);
  assert.ok(label.x-30>=4);assert.ok(p.left+p.width<=width-4);
 }
});
