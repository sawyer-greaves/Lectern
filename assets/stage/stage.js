"use strict";
const slide = document.querySelector(".slide");
// Covered/background windows can pause animation frames; never await them forever.
window.afterPaint = () => Promise.race([
  new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))),
  new Promise(resolve => setTimeout(resolve, 200))
]);
let canvasOptions={active:false,snapping:true,reference:4};
let snapGuides=[];
const fitSlide = () => {
  const {scale,left,width}=LecternGeometry.viewport(innerWidth,innerHeight,slide.offsetWidth,slide.offsetHeight);
  slide.style.left = `${left + width / 2}px`;
  slide.style.transform = `translate(-50%, -50%) scale(${scale})`;
  window.updateLayoutAids?.();
  window.updateTemplateGuides?.();
};
window.setCanvasOptions=options=>{
  canvasOptions=options;
  document.body.classList.toggle('canvas-workspace',options.active);
  snapGuides=[];fitSlide();
};
new ResizeObserver(fitSlide).observe(document.documentElement);
fitSlide();

// Native code awaits bundled fonts and mathematics before enabling editing.
const renderSlide = async () => {
  document.documentElement.dataset.renderState = "loading";
  document.getElementById("render-error").hidden=true;
  document.getElementById("render-error").hidden = true;
  try {
    const macros = JSON.parse(slide.dataset.macros);
    const errors = LecternMath.renderAll(slide, macros);
    if (errors) {
      const message = document.getElementById('render-error');
      message.hidden = false;
      message.textContent = `${errors} equation${errors === 1 ? ' needs' : 's need'} attention. Select the object to edit its source.`;
    }
    await document.fonts.ready;
    if(!LecternFitReferences(slide)){
      const warning=document.getElementById('render-error');warning.hidden=false;warning.textContent='References do not fit. Open Citations and turn off the generated slide or reduce the cited list before exporting.';
    }
    if ([...document.fonts].some(font => font.family.startsWith('KaTeX_') && font.status === 'error')) {
      throw new Error('The bundled mathematics fonts did not load.');
    }
    await Promise.all([...slide.querySelectorAll('img.linked-figure, img.template-logo, img.slide-background, .template-component img')].map(async image => {
      try { await image.decode(); }
      catch (_) {
        const placeholder = document.createElement('div'); placeholder.className = 'figure-placeholder';
        placeholder.dataset.asset = image.dataset.asset;
        placeholder.textContent = 'Figure preview unavailable. Use Relink in the inspector.';
        image.replaceWith(placeholder);
      }
    }));
    document.documentElement.dataset.renderState = "ready";
    return true;
  } catch (error) {
    const message = document.getElementById("render-error");
    message.hidden = false;
    message.textContent = `This slide could not be displayed: ${error.message}`;
    document.documentElement.dataset.renderState = "error";
    return false;
  }
};
window.slideReady = renderSlide();

// Only bounded, typed requests cross this channel. Rust validates every change.
const send = request => window.webkit.messageHandlers.editor.postMessage(JSON.stringify({session: slide.dataset.session, ...request}));
window.editorEnabled = false;
let selected = null;
let gesture = null;
let editing = false;
let playing = false;
let closePlayback = null;
window.editorSelect = id => {
  selected = id;
  document.querySelectorAll('.element').forEach(element => element.classList.toggle('selected', element.dataset.id === id));
  window.updateLayoutAids?.();
};
const select = id => { window.editorSelect(id); send({kind: 'select', id}); };
const rectangle = element => ['left', 'top', 'width', 'height'].map(key => parseFloat(element.style[key]));
const figureRectangle = element => {
  const rect = rectangle(element), image = element.querySelector('img.linked-figure');
  if (!image?.naturalWidth || !image.naturalHeight) return rect;
  const scale = Math.min(rect[2]/image.naturalWidth,rect[3]/image.naturalHeight);
  const width = Math.min(rect[2],Math.max(1,image.naturalWidth*scale)), height = Math.min(rect[3],Math.max(1,image.naturalHeight*scale));
  return [rect[0]+(rect[2]-width)/2,rect[1]+(rect[3]-height)/2,width,height];
};
const place = (element, rect) => {
  ['left', 'top', 'width', 'height'].forEach((key, i) => { element.style[key] = `${rect[i]}px`; });
  window.updateLayoutAids?.();
};
// Viewport-only aids: selection boxes and projections share screen-space widths at every zoom.
// This overlay is outside the paper and never part of deck data or slide HTML.
const aids = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
aids.classList.add('layout-aids'); aids.setAttribute('aria-hidden', 'true');
document.body.append(aids);
const aidNode = (tag, attributes, text) => {
  const node = document.createElementNS('http://www.w3.org/2000/svg', tag);
  for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, value);
  if (text !== undefined) node.textContent = text;
  return node;
};
window.setEditorAccent = (color,rgb) => {
  document.documentElement.style.setProperty('--editor-accent',color);
  document.documentElement.style.setProperty('--editor-snap',LecternGeometry.snapColor(rgb));
};
window.updateLayoutAids = () => {
  const paper = slide.getBoundingClientRect();
  const rulers = aidNode('g', {class: 'rulers'});
  rulers.append(aidNode('rect', {x: paper.left, y: paper.top - 28, width: paper.width, height: 24}),
    aidNode('rect', {x: paper.left - 28, y: paper.top, width: 24, height: paper.height}));
  for (const axis of ['x', 'y']) {
    const length = axis === 'x' ? paper.width : paper.height;
    const labels = length >= 450 ? [0, .1, .2, .3, .4, .5, .6, .7, .8, .9, 1] : [0, .25, .5, .75, 1];
    for (let tick = 0; tick <= 20; tick++) {
      const fraction = tick / 20, major = labels.includes(fraction), depth = major ? 7 : 3;
      const x = paper.left + fraction * paper.width, y = paper.top + fraction * paper.height;
      rulers.append(aidNode('line', axis === 'x' ? {x1: x, x2: x, y1: paper.top - 4, y2: paper.top - 4 - depth}
        : {y1: y, y2: y, x1: paper.left - 4, x2: paper.left - 4 - depth}));
      if (major) rulers.append(aidNode('text', {...LecternGeometry.rulerLabel(axis,fraction,paper),
        'data-axis':axis,'data-fraction':fraction},String(fraction)));
    }
  }
  const guides = aidNode('g', {class: 'selection-guides'});
  const element = [...slide.querySelectorAll('.element')].find(element => element.dataset.id === selected);
  if (element) {
    const box = element.getBoundingClientRect();
    guides.append(aidNode('rect', {class: 'selection-box', x: box.left, y: box.top, width: box.width, height: box.height}));
    const centerX = (box.left + box.right) / 2, centerY = (box.top + box.bottom) / 2;
    for (const [i, x] of [box.left, centerX, box.right].entries()) guides.append(aidNode('line',
      {class: i === 1 ? 'center-guide' : 'edge-guide', x1: x, x2: x, y1: paper.top - 28, y2: i === 1 ? centerY : box.top}));
    for (const [i, y] of [box.top, centerY, box.bottom].entries()) guides.append(aidNode('line',
      {class: i === 1 ? 'center-guide' : 'edge-guide', y1: y, y2: y, x1: paper.left - 28, x2: i === 1 ? centerX : box.left}));
  }
  const snaps=aidNode('g',{class:'snap-guides'});
  const scale=paper.width/slide.offsetWidth;
  for(const {axis,value} of snapGuides){const coordinate=(axis?paper.top:paper.left)+value*scale;
    const points=axis?{x1:0,x2:innerWidth,y1:coordinate,y2:coordinate}:{y1:0,y2:innerHeight,x1:coordinate,x2:coordinate};
    snaps.append(aidNode('line',{class:'snap-halo',...points}),aidNode('line',{class:'snap-line',...points}));}
  // Keep off-slide selection and snap projections out of both label bands.
  const defs=aidNode('defs',{}),mask=aidNode('mask',{id:'ruler-label-clearance',maskUnits:'userSpaceOnUse',x:0,y:0,width:innerWidth,height:innerHeight});
  mask.append(aidNode('rect',{x:0,y:0,width:innerWidth,height:innerHeight,fill:'white'}),
    aidNode('rect',{x:paper.left-6,y:paper.top-28,width:paper.width+12,height:15,fill:'black'}),
    aidNode('rect',{x:paper.left-40,y:paper.top-7,width:27,height:paper.height+14,fill:'black'}));
  defs.append(mask);for(const group of [guides,snaps])group.setAttribute('mask','url(#ruler-label-clearance)');
  aids.replaceChildren(defs,rulers, guides, snaps);
};
window.updateLayoutAids();
const addHandles = () => {
for (const element of document.querySelectorAll('.element')) {
  const handle = document.createElement('span');
  handle.className = 'resize-handle';
  handle.title = element.querySelector('img.linked-figure') ? 'Resize figure · keeps image proportions' : 'Resize object · hold Shift to preserve proportions';
  handle.setAttribute('aria-label', handle.title);
  element.append(handle);
}
};
addHandles();
// Trusted HTML comes only from the validated Rust renderer, passed as data.
window.editorRender = async (html, session) => {
  finishGesture(true);
  const paper = new DOMParser().parseFromString(html, 'text/html').querySelector('.slide');
  if (!paper) throw new Error('Missing slide content');
  slide.replaceChildren(...paper.childNodes);
  // Copy the validated article's colors, typography and dimensions as well as its
  // children. Draft theme/template previews must not retain the previous palette.
  slide.style.cssText = paper.style.cssText;
  for (const name of ['data-macros', 'data-width', 'data-height', 'data-reveal-steps', 'data-citation-labels', 'aria-label']) {
    slide.setAttribute(name, paper.getAttribute(name));
  }
  fitSlide();
  slide.dataset.session = session;
  if (window.activeTextEditor) { window.activeTextEditor.destroy(); window.activeTextEditor = null; }
  editing = false; closeText = null;
  addHandles();
  window.editorSelect(selected);
  window.slideReady = renderSlide();
  return await window.slideReady;
};
slide.addEventListener('click',event=>{const b=event.target.closest('.interact-html');if(!b||!window.editorEnabled||editing||playing)return;event.preventDefault();event.stopPropagation();finishGesture(true);send({kind:'interact',id:b.dataset.objectId});});
// Playback is an explicit temporary preview, separate from editable slide objects.
slide.addEventListener('click', event => {
  const button = event.target.closest('.preview-video');
  if (!button || !window.editorEnabled || editing || playing) return;
  event.preventDefault(); event.stopPropagation(); finishGesture(true);
  const object = button.closest('.video-element');
  const overlay = document.createElement('section'); overlay.className = 'media-preview';
  const header = document.createElement('nav');
  const close = document.createElement('button'); close.textContent = 'Close preview (Esc)'; header.append(close);
  const message = document.createElement('p'); message.setAttribute('role', 'status');
  const gif = object.dataset.kind === 'gif';
  const media = document.createElement(gif ? 'img' : 'video');
  media.className = 'preview-player';
  const download = new AbortController(); let mediaURL = null; let active = true;
  if (gif) media.src = object.dataset.media;
  if (gif) media.alt = 'Animated GIF preview';
  else { media.controls = true; media.playsInline = true; media.muted = object.dataset.muted === 'true'; media.loop = object.dataset.loop === 'true'; }
  media.addEventListener('error', () => { message.textContent = 'Cannot play this media. Its encoding may be unsupported or its file may have changed. Close preview to relink or restore it.'; });
  overlay.append(header, media, message); document.body.append(overlay);
  playing = true; document.body.classList.add('previewing'); send({kind:'playback', active:true});
  closePlayback = () => {
    if (!active) return; active = false;
    download.abort();
    if (!gif) { media.pause(); media.removeAttribute('src'); media.load(); } else media.removeAttribute('src');
    if (mediaURL) URL.revokeObjectURL(mediaURL);
    overlay.remove(); playing = false; document.body.classList.remove('previewing');
    send({kind:'playback', active:false}); closePlayback = null;
  };
  close.addEventListener('click', closePlayback); close.focus();
  if (!gif) {
    message.textContent = 'Loading local video…';
    // WebKit's GStreamer media source supports blob URLs, not app schemes.
    // Fetch only our validated local asset route; release the active blob on close.
    (async () => {
      try {
        const response = await fetch(object.dataset.media, {signal: download.signal});
        if (!response.ok) throw new Error('The local video source is unavailable.');
        const blob = await response.blob(); if (!active) return;
        mediaURL = URL.createObjectURL(blob); media.src = mediaURL;
        await media.play(); message.textContent = '';
      } catch (error) {
        if (error.name !== 'AbortError' && active) message.textContent = 'Cannot start preview. Press Play or close preview and check the source encoding.';
      }
    })();
  }
});
window.closeMediaPreview = () => closePlayback?.();
slide.addEventListener('pointerdown', event => {
  if (!window.editorEnabled || editing || playing || event.button !== 0 || event.target.closest('.preview-video,.interact-html')) return;
  const element = event.target.closest('.element');
  if (!element) { select(null); return; }
  event.preventDefault();
  select(element.dataset.id);
  const scale = slide.getBoundingClientRect().width / slide.offsetWidth;
  gesture = {element, rect: rectangle(element), x: event.clientX, y: event.clientY, scale,
    resize: event.target.classList.contains('resize-handle'), pointer: event.pointerId, moved: false};
  gesture.figure = gesture.resize && !!element.querySelector('img.linked-figure')?.naturalWidth;
  gesture.startRect = gesture.figure ? figureRectangle(element) : gesture.rect;
  if (event.isTrusted) element.setPointerCapture(event.pointerId);
  document.body.classList.add('dragging');
});
slide.addEventListener('pointermove', event => {
  if (!gesture || gesture.pointer !== event.pointerId) return;
  const {element, startRect: rect, x, y, scale, resize} = gesture;
  // Ignore click jitter so a real double-click can reliably enter text editing.
  if (!gesture.moved && Math.hypot(event.clientX - x, event.clientY - y) < 3) return;
  gesture.moved = true;
  const dx = (event.clientX - x) / scale, dy = (event.clientY - y) / scale;
  let next;
  snapGuides=[];
  if(resize)next=LecternGeometry.resize(rect,dx,dy,slide.offsetWidth,slide.offsetHeight,event.shiftKey||gesture.figure);
  else {
    next=LecternGeometry.move(rect,dx,dy,slide.offsetWidth,slide.offsetHeight);
    if(canvasOptions.snapping&&!event.altKey){
      const others=[...slide.querySelectorAll('.element')].filter(e=>e!==element).map(rectangle);
      const snapped=LecternGeometry.snap(next,others,slide.offsetWidth,slide.offsetHeight,canvasOptions.reference,6/scale);
      next=snapped.rect;snapGuides=snapped.guides;
    }
  }
  place(element, next);
});
const finishGesture = cancel => {
  if (!gesture) return;
  const {element, rect: before, pointer} = gesture;
  const after = rectangle(element);
  gesture = null;snapGuides=[];
  document.body.classList.remove('dragging');
  if (element.hasPointerCapture(pointer)) element.releasePointerCapture(pointer);
  if (cancel) { place(element, before); return; }
  window.updateLayoutAids();
  if (after.some((value, i) => value !== before[i])) {
    const [x, y, width, height] = after;
    send({kind: 'rect', id: element.dataset.id, rect: {x, y, width, height}});
  }
};
slide.addEventListener('pointerup', () => finishGesture(false));
slide.addEventListener('pointercancel', () => finishGesture(true));
slide.addEventListener('lostpointercapture', () => finishGesture(true));
let closeText = null;
window.editorPreview = (id, source, html) => {
  const element = [...document.querySelectorAll('.element')].find(element => element.dataset.id === id);
  const text = element?.querySelector('.text-element');
  if (!text) return;
  text.dataset.source = source; text.innerHTML = html;
  LecternMath.renderAll(text, JSON.parse(slide.dataset.macros));

};
document.addEventListener('pointerdown', event => {
  if(window.editorEnabled&&!editing&&!playing&&!event.target.closest('.slide'))select(null);
  if (editing && !event.target.closest('.direct-editor')) {
    event.preventDefault(); event.stopPropagation(); closeText(true);
  }
}, true);
window.finishTextEditing = () => { if (editing && closeText) closeText(true); };
window.cancelTextEditing = () => { if (editing && closeText) closeText(false); };
slide.addEventListener('dblclick', event => {
  if (!window.editorEnabled || editing) return;
  const element = event.target.closest('.element');
  const text = element?.querySelector('.text-element');
  if (!text) return;
  let visible = 0;
  const caret = document.caretRangeFromPoint(event.clientX,event.clientY);
  if (caret && text.contains(caret.startContainer)) {
    const range = document.createRange(); range.setStart(text,0); range.setEnd(caret.startContainer,caret.startOffset);
    const before = range.cloneContents();
    for (const equation of before.querySelectorAll('[data-equation]')) equation.textContent = equation.dataset.equation;
    visible = before.textContent.length;
  }
  const initial = text.dataset.source;
  const math = event.target.closest('[data-equation]');
  if (math) visible = -1;
  select(element.dataset.id); editing = true;
  send({kind:'editing',active:true});
  const panel = document.createElement('div'); panel.className = 'direct-editor';
  const root = document.createElement('div'); root.className = 'inline-editor text-element';
  const style = getComputedStyle(text);
  for (const key of ['fontFamily','fontSize','fontWeight','fontStyle','lineHeight','letterSpacing','color','textAlign','padding','background','border','borderRadius']) root.style[key] = style[key];
  root.style.setProperty('--code-font',style.getPropertyValue('--code-font'));
  const [x,y,width,height] = rectangle(element);
  Object.assign(panel.style,{left:`${x}px`,top:`${y}px`,width:`${width}px`,height:`${height}px`});
  text.style.visibility = 'hidden';
  panel.append(root); slide.append(panel);
  window.setTextAlignment = align => {
    if(!['left','center','right'].includes(align))return;
    root.style.textAlign=align;text.style.textAlign=align;
    send({kind:'align',id:element.dataset.id,align});root.focus();
  };
  closeText = accept => {
    editing = false; window.activeTextEditor.destroy(); window.activeTextEditor = null;
    send(accept ? {kind:'editing',active:false} : {kind:'cancel_editing'});
    text.style.visibility = ''; panel.remove(); closeText = null; window.setTextAlignment=null;
  };
  window.activeTextEditor = LecternInline.create(root,initial,source => send({kind:'text',id:element.dataset.id,text:source}),accept=>closeText(accept));
  window.activeTextEditor.select(visible < 0 ? (LecternInline.expressions(initial)[[...text.querySelectorAll('[data-equation]')].indexOf(math)]?.offset ?? 0) : LecternInline.visibleOffset(initial,visible));
});
document.addEventListener('keydown', event => {
  if (playing) { if (event.key === 'Escape') { event.preventDefault(); closePlayback?.(); } return; }
  if (!window.editorEnabled || editing) return;
  if (event.key === 'Escape') { finishGesture(true); select(null); return; }
  if (gesture) return;
  const modified = event.ctrlKey || event.metaKey;
  let kind;
  if (modified && event.key.toLowerCase() === 'z') kind = event.shiftKey ? 'redo' : 'undo';
  else if (modified && event.key.toLowerCase() === 'y') kind = 'redo';
  else if (!modified && !event.altKey && !event.shiftKey) {
    const direction = {ArrowLeft:'left', ArrowRight:'right', ArrowUp:'up', ArrowDown:'down'}[event.key];
    if (selected && direction) { event.preventDefault(); send({kind:'nudge', direction}); return; }
    if (['Delete', 'Backspace'].includes(event.key) && selected) kind = 'delete';
    else if (['ArrowLeft', 'ArrowUp', 'PageUp'].includes(event.key)) kind = 'previous';
    else if (['ArrowRight', 'ArrowDown', 'PageDown'].includes(event.key)) kind = 'next';
  }
  if (kind) { event.preventDefault(); send({kind}); }
});

// Template editor chrome shares WebKit's compositor with its live components.
// Replace the complete SVG frame; no transparent native drawing layer can retain trails.
let templatePreviewState=null,templateAids=null;
window.templatePreview=state=>{templatePreviewState=state;window.updateTemplateGuides();};
window.updateTemplateGuides=()=>{
 if(!templatePreviewState)return;
 if(!templateAids){templateAids=aidNode('svg',{class:'layout-aids template-guides','aria-hidden':'true'});document.body.append(templateAids);}
 const state=templatePreviewState;
 for(const p of state.parts){const e=[...slide.querySelectorAll('.template-component')].find(e=>e.dataset.component===p.name);if(e){for(const[k,v]of Object.entries(p.rect))e.style[({x:"left",y:"top"})[k]||k]=`${v*100}%`;}}
 const paper=slide.getBoundingClientRect(),nodes=[];
 const box=r=>({x:paper.left+r.x*paper.width,y:paper.top+r.y*paper.height,width:r.width*paper.width,height:r.height*paper.height});
 nodes.push(aidNode('rect',{...box(state.area),fill:'none',stroke:'#888','stroke-width':1,'stroke-dasharray':'4 4'}));
 for(const p of state.parts){const b=box(p.rect),active=p.name===state.selected;nodes.push(aidNode('rect',{...b,fill:'none',stroke:'var(--editor-accent,#3584e4)','stroke-width':active?2:1,opacity:active?1:.5}));if(active)nodes.push(aidNode('rect',{x:b.x+b.width-5,y:b.y+b.height-5,width:10,height:10,fill:'var(--editor-accent,#3584e4)'}));}
 for(const[axis,value]of state.guides){const c=axis?paper.top+value*paper.height:paper.left+value*paper.width;const line=axis?{x1:paper.left,x2:paper.right,y1:c,y2:c}:{x1:c,x2:c,y1:paper.top,y2:paper.bottom};nodes.push(aidNode('line',{...line,stroke:'#fff','stroke-width':5}));nodes.push(aidNode('line',{...line,stroke:'var(--editor-snap,#e66100)','stroke-width':3}));}
 templateAids.replaceChildren(...nodes);
};
