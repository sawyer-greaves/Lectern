// Trusted print preparation: raster layers preserve stacking and instant reveal groups.
async function lecternPptxLayers(plan) {
  await window.exportReady;
  const original=[...document.querySelectorAll('.slide')], pages=[];
  if (!Array.isArray(plan)||plan.length>2048) throw Error('Too many PowerPoint image layers');
  for (const layer of plan) {
    const source=original[layer.slide];if(!source)throw Error('PowerPoint slide missing');
    const page=source.cloneNode(false);page.hidden=false;page.style.transform='none';
    if(!layer.background)page.classList.add('pptx-transparent');
    const wanted=new Set(layer.objects);
    for (const child of source.children) {
      if(child.classList.contains('element') ? wanted.has(child.dataset.id) : layer.background) page.append(child.cloneNode(true));
    }
    if(page.querySelectorAll('.element').length!==wanted.size)throw Error('PowerPoint layer object mismatch');
    pages.push(page);
  }
  const style=document.createElement('style');
  style.textContent=`html,body{margin:0!important;padding:0!important;overflow:hidden!important;background:transparent!important}
    #slides{position:absolute!important;inset:0!important} .slide{position:absolute!important;left:0!important;top:0!important;box-shadow:none!important;transform-origin:0 0!important}
    .slide.pptx-transparent{background:transparent!important}.slide.pptx-transparent::before{display:none!important}
    #viewer-controls,#export-status,.play-media,.interact-html{display:none!important}`;
  document.head.append(style);document.querySelector('#slides').replaceChildren();
  window.lecternPptxShow=async(index,width,height)=>{
    const page=pages[index];if(!page)throw Error('PowerPoint layer missing');
    document.documentElement.style.width=document.body.style.width=width+'px';
    document.documentElement.style.height=document.body.style.height=height+'px';
    document.querySelector('#slides').replaceChildren(page);
    page.style.setProperty('transform',`scale(${width/parseFloat(getComputedStyle(page).width)})`,'important');
    await Promise.all([...document.images].map(image=>image.decode()));await document.fonts.ready;
    await new Promise(resolve=>setTimeout(resolve,100));
    return true;
  };
  return pages.length;
}
