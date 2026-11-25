// Read only the trusted, rendered template chrome after fonts have settled.
const slide=document.querySelector('.slide'), paper=slide.getBoundingClientRect();
const parts=[];
function add(kind,selector){
 const e=document.querySelector(selector);if(!e||getComputedStyle(e).display==='none'||!e.getClientRects().length)return;
 const style=getComputedStyle(e), r=e.getBoundingClientRect();
 let x=(r.left-paper.left)/paper.width,y=(r.top-paper.top)/paper.height,w=r.width/paper.width,h=r.height/paper.height;
 const header=document.querySelector('.slide-header')?.getBoundingClientRect(),footer=document.querySelector('.slide-footer')?.getBoundingClientRect();
 if(kind==='institution'){w=(header.width*.74)/paper.width-(x-(header.left-paper.left)/paper.width);}
 if(kind==='section'){w=header.width*.24/paper.width;x=(header.right-paper.left)/paper.width-w;}
 if(kind==='department')w=footer.width*.8/paper.width;
 if(kind==='slide_number'){w=footer.width*.2/paper.width;x=(footer.right-paper.left)/paper.width-w;}
 if(kind==='logo'&&e.classList.contains('brand-mark')){const height=e.offsetHeight/720;y+=(h-height)/2;h=height;}
 if(kind==='divider'){h=.01;y=(r.bottom-paper.top)/paper.height-.5/720-h/2;}
 let typography=style;
 if(kind==='roadmap'){const probe=document.createElement('span');probe.className='roadmap-section future';e.appendChild(probe);const cs=getComputedStyle(probe);typography={fontSize:cs.fontSize,fontWeight:cs.fontWeight,letterSpacing:cs.letterSpacing,color:cs.color};probe.remove();}
 x=Math.min(.99,Math.max(0,x));y=Math.min(.99,Math.max(0,y));w=Math.max(.01,Math.min(1-x,w));h=Math.max(.01,Math.min(1-y,h));
 const rgb=(kind==='divider'?style.borderBottomColor:typography.color).match(/[\d.]+/g).slice(0,3);const color="#"+rgb.map(n=>Math.round(Number(n)).toString(16).padStart(2,"0")).join("");
 parts.push({color,kind,rect:{x,y,width:w,height:h},font_size:parseFloat(typography.fontSize),font_weight:parseInt(typography.fontWeight)||400,letter_spacing:parseFloat(typography.letterSpacing)||0});
}
add('logo','.wordmark > :first-child');add('institution','.wordmark > :last-child');add('section','.slide-header > .section');add('department','.slide-footer > .department');add('slide_number','.slide-footer > :last-child');add('roadmap','.roadmap');add('divider','.slide-header');
return JSON.stringify(parts);
