"use strict";
(() => {
  const slides=[...document.querySelectorAll('.slide')], count=document.querySelector('#slide-count');
  if (window.lecternPDF) document.documentElement.dataset.pdf='true';
  let index=0, closeMedia=null;
  function fit() {for(const slide of slides) {const scale=Math.min(innerWidth/+slide.dataset.width,innerHeight/+slide.dataset.height);slide.style.transform=`translate(-50%,-50%) scale(${scale})`;}}
  function show(next) {
    closeMedia?.();index=Math.max(0,Math.min(slides.length-1,next));
    slides.forEach((slide,i)=>slide.hidden=i!==index);count.textContent=`${index+1} / ${slides.length}`;
    document.querySelector('#previous').disabled=index===0;document.querySelector('#next').disabled=index===slides.length-1;fit();
  }
  document.querySelector('#previous').onclick=()=>show(index-1);document.querySelector('#next').onclick=()=>show(index+1);
  document.querySelector('#fullscreen').onclick=()=>document.fullscreenElement?document.exitFullscreen():document.documentElement.requestFullscreen?.().catch(()=>{});
  addEventListener('resize',fit);
  addEventListener('keydown',event=>{
    if (event.target?.closest?.('video,button') && event.key===' ')return;
    if(closeMedia){if(event.key==='Escape'){event.preventDefault();closeMedia();}return;}
    if(event.altKey||event.ctrlKey||event.metaKey)return;
    let next;if(['ArrowRight','ArrowDown','PageDown',' '].includes(event.key))next=index+1;
    else if(['ArrowLeft','ArrowUp','PageUp'].includes(event.key))next=index-1;
    else if(event.key==='Home')next=0;else if(event.key==='End')next=slides.length-1;
    if(next!==undefined){event.preventDefault();show(next);}
  });
  document.addEventListener('click',event=>{
    const button=event.target?.closest?.('.play-media');if(!button||window.lecternPDF||closeMedia)return;
    const object=button.closest('.video-element'),source=window.lecternMedia[object.dataset.mediaId];if(!source)return;
    const [mime,base64]=source,parts=[];
    for(let offset=0;offset<base64.length;offset+=65536){const chunk=atob(base64.slice(offset,offset+65536));parts.push(Uint8Array.from(chunk,c=>c.charCodeAt(0)));}
    const url=URL.createObjectURL(new Blob(parts,{type:mime})),overlay=document.createElement('section');overlay.className='media-preview';
    const nav=document.createElement('nav'),close=document.createElement('button');close.textContent='Close preview (Esc)';nav.append(close);
    const player=document.createElement(mime==='image/gif'?'img':'video');player.className='preview-player';player.src=url;
    const message=document.createElement('p');message.setAttribute('role','status');
    if(player.tagName==='VIDEO'){player.controls=true;player.playsInline=true;player.muted=object.dataset.muted==='true';player.loop=object.dataset.loop==='true';}
    else player.alt='Animated GIF';
    player.onerror=()=>message.textContent='This browser could not decode the frozen media.';
    overlay.append(nav,player,message);document.body.append(overlay);
    closeMedia=()=>{if(player.pause)player.pause();player.removeAttribute('src');if(player.load)player.load();URL.revokeObjectURL(url);overlay.remove();closeMedia=null;button.focus();};
    close.onclick=closeMedia;close.focus();if(player.play)player.play().catch(()=>message.textContent='Press Play to begin.');
  });
  document.addEventListener('click',event=>{
    const button=event.target.closest?.('.interact-html');if(!button||window.lecternPDF||closeMedia)return;
    const source=window.lecternHTML[button.closest('.interactive-element').dataset.htmlId];if(!source)return;
    const overlay=document.createElement('section');overlay.className='media-preview';const nav=document.createElement('nav'),close=document.createElement('button');close.textContent='Close interactive figure (Esc)';nav.append(close);overlay.append(nav);document.body.append(overlay);
    const widget=LecternInteractive.open(source,overlay,()=>closeMedia?.());
    closeMedia=()=>{widget.dispose();overlay.remove();closeMedia=null;button.focus();};close.onclick=closeMedia;close.focus();
  });
  addEventListener('pagehide',()=>closeMedia?.());
  window.lecternShow=show;
  window.exportReady=(async()=>{
    let errors=0;for(const slide of slides)errors+=LecternMath.renderAll(slide,JSON.parse(slide.dataset.macros));
    // Lay out every slide before waiting for all embedded font and image loads.
    for(const slide of slides){slide.hidden=false;slide.getBoundingClientRect();}
    await Promise.all([...document.images].map(image=>image.decode()));await document.fonts.ready;
    if([...document.fonts].some(font=>font.status==='error'))throw Error('An embedded font could not be loaded. Choose a supported font.');
    if(errors)throw Error(`${errors} equation(s) could not be typeset. Correct them before exporting.`);
    show(0);await new Promise(resolve=>setTimeout(resolve,30));return true;
  })().catch(error=>{window.exportError=String(error.message||error);document.querySelector('#export-status').textContent=window.exportError;throw error;});
})();
