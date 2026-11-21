"use strict";
const slide = document.querySelector(".slide");
const fitSlide = () => {
  const scale = Math.max(0.01, Math.min((innerWidth - 64) / slide.offsetWidth, (innerHeight - 64) / slide.offsetHeight));
  slide.style.transform = `translate(-50%, -50%) scale(${scale})`;
};
new ResizeObserver(fitSlide).observe(document.documentElement);
fitSlide();

// Native code awaits bundled fonts and mathematics before enabling editing.
const renderSlide = async () => {
  document.documentElement.dataset.renderState = "loading";
  document.getElementById("render-error").hidden = true;
  try {
    const macros = JSON.parse(slide.dataset.macros);
    const equations = [...document.querySelectorAll("[data-equation]")];
    for (const equation of equations) {
      katex.render(equation.dataset.equation, equation, {
        displayMode: true, throwOnError: true, trust: false, strict: "error", output: "htmlAndMathml", macros: {...macros},
        maxExpand: 1000, maxSize: 100
      });
      equation.getBoundingClientRect();
    }
    await document.fonts.ready;
    if (equations.length && ![...document.fonts].some(font => font.family.startsWith("KaTeX_") && font.status === "loaded")) {
      throw new Error("The bundled mathematics fonts did not load.");
    }
    document.documentElement.dataset.renderState = "ready";
    return true;
  } catch (error) {
    const message = document.getElementById("render-error");
    message.hidden = false;
    message.textContent = `This equation could not be displayed: ${error.message}`;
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
window.editorSelect = id => {
  selected = id;
  document.querySelectorAll('.element').forEach(element => element.classList.toggle('selected', element.dataset.id === id));
};
const select = id => { window.editorSelect(id); send({kind: 'select', id}); };
const rectangle = element => ['left', 'top', 'width', 'height'].map(key => parseFloat(element.style[key]));
const place = (element, rect) => ['left', 'top', 'width', 'height'].forEach((key, i) => { element.style[key] = `${rect[i]}px`; });
const addHandles = () => {
for (const element of document.querySelectorAll('.element')) {
  const handle = document.createElement('span');
  handle.className = 'resize-handle';
  handle.setAttribute('aria-label', 'Resize object');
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
  slide.dataset.macros = paper.dataset.macros;
  slide.dataset.session = session;
  editing = false; closeText = null;
  addHandles();
  window.editorSelect(selected);
  window.slideReady = renderSlide();
  return await window.slideReady;
};
slide.addEventListener('pointerdown', event => {
  if (!window.editorEnabled || editing || event.button !== 0) return;
  const element = event.target.closest('.element');
  if (!element) { select(null); return; }
  event.preventDefault();
  select(element.dataset.id);
  const scale = slide.getBoundingClientRect().width / slide.offsetWidth;
  gesture = {element, rect: rectangle(element), x: event.clientX, y: event.clientY, scale,
    resize: event.target.classList.contains('resize-handle'), pointer: event.pointerId, moved: false};
  if (event.isTrusted) element.setPointerCapture(event.pointerId);
  document.body.classList.add('dragging');
});
slide.addEventListener('pointermove', event => {
  if (!gesture || gesture.pointer !== event.pointerId) return;
  const {element, rect, x, y, scale, resize} = gesture;
  // Ignore click jitter so a real double-click can reliably enter text editing.
  if (!gesture.moved && Math.hypot(event.clientX - x, event.clientY - y) < 3) return;
  gesture.moved = true;
  const dx = (event.clientX - x) / scale, dy = (event.clientY - y) / scale;
  const next = [...rect];
  if (resize) {
    next[2] = Math.max(1, Math.min(slide.offsetWidth - rect[0], rect[2] + dx));
    next[3] = Math.max(1, Math.min(slide.offsetHeight - rect[1], rect[3] + dy));
  } else {
    next[0] = Math.max(0, Math.min(slide.offsetWidth - rect[2], rect[0] + dx));
    next[1] = Math.max(0, Math.min(slide.offsetHeight - rect[3], rect[1] + dy));
  }
  place(element, next);
});
const finishGesture = cancel => {
  if (!gesture) return;
  const {element, rect: before, pointer} = gesture;
  const after = rectangle(element);
  gesture = null;
  document.body.classList.remove('dragging');
  if (element.hasPointerCapture(pointer)) element.releasePointerCapture(pointer);
  if (cancel) { place(element, before); return; }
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
  const preview = document.querySelector('.live-preview');
  if (preview) preview.innerHTML = html;
};
document.addEventListener('pointerdown', event => {
  if (editing && !event.target.closest('.direct-editor')) {
    event.preventDefault(); event.stopPropagation(); closeText(true);
  }
}, true);
window.addEventListener('blur', () => {
  // A queued blur from the previously focused native field can arrive after
  // double-click opened the editor. Close only if focus is still outside.
  setTimeout(() => { if (editing && !document.hasFocus()) closeText(true); }, 0);
});
slide.addEventListener('dblclick', event => {
  if (!window.editorEnabled || editing) return;
  const element = event.target.closest('.element');
  const text = element?.querySelector('.text-element');
  if (!text) return;
  select(element.dataset.id);
  editing = true;
  send({kind: 'editing', active: true});
  const panel = document.createElement('div'); panel.className = 'direct-editor';
  panel.style.fontSize = `${Math.max(24, Math.min(48, parseFloat(getComputedStyle(text).fontSize)))}px`;
  const [x, y, width, height] = rectangle(element);
  const editWidth = Math.min(slide.offsetWidth, Math.max(600, width)), editHeight = Math.min(slide.offsetHeight, Math.max(400, height));
  Object.assign(panel.style, {left: `${Math.min(x, slide.offsetWidth - editWidth)}px`,
    top: `${Math.min(y, slide.offsetHeight - editHeight)}px`, width: `${editWidth}px`, height: `${editHeight}px`});
  const input = document.createElement('textarea'); input.value = text.dataset.source;
  input.setAttribute('aria-label', 'Text source');
  const preview = document.createElement('div'); preview.className = 'live-preview text-element'; preview.innerHTML = text.innerHTML;
  const error = document.createElement('span'); error.className = 'edit-error';
  const valid = () => !input.value.includes('\0') && new TextEncoder().encode(input.value).length <= 100000;
  const changed = () => {
    error.textContent = valid() ? '' : 'Text is too long or contains invalid characters';
    if (valid()) send({kind: 'text', id: element.dataset.id, text: input.value});
  };
  const controls = document.createElement('nav');
  const done = document.createElement('button'); done.textContent = 'Done';
  const cancel = document.createElement('button'); cancel.textContent = 'Cancel (Esc)';
  closeText = accept => {
    if (accept && !valid()) { changed(); return; }
    if (accept) changed();
    editing = false;
    send(accept ? {kind: 'editing', active: false} : {kind:'cancel_editing'});
    panel.remove(); closeText = null;
  };
  done.addEventListener('click', () => closeText(true)); cancel.addEventListener('click', () => closeText(false));
  input.addEventListener('input', changed);
  input.addEventListener('keydown', event => {
    if ((event.ctrlKey || event.metaKey) && ['b','i'].includes(event.key.toLowerCase())) {
      event.preventDefault(); event.stopPropagation();
      const marker = event.key.toLowerCase() === 'b' ? '**' : '*';
      const a = input.selectionStart, b = input.selectionEnd;
      const before = input.value.slice(0,a), after = input.value.slice(b);
      const boldBoundary = marker === '*' && before.endsWith('**') && !before.endsWith('***');
      if (!boldBoundary && before.endsWith(marker) && after.startsWith(marker)) {
        input.setRangeText(input.value.slice(a,b), a-marker.length, b+marker.length, 'select');
      } else {
        input.setRangeText(marker + input.value.slice(a,b) + marker, a, b, 'select');
        input.setSelectionRange(a+marker.length, b+marker.length);
      }
      changed(); return;
    }
    if (event.key === 'Escape' || (event.key === 'Enter' && (event.ctrlKey || event.metaKey))) {
      event.preventDefault(); event.stopPropagation(); closeText(event.key === 'Enter');
    }
  });
  controls.append(done, cancel, error); panel.append(input, preview, controls); slide.append(panel); input.focus();
});
document.addEventListener('keydown', event => {
  if (!window.editorEnabled || editing) return;
  if (event.key === 'Escape') { finishGesture(true); select(null); return; }
  if (gesture) return;
  const modified = event.ctrlKey || event.metaKey;
  let kind;
  if (modified && event.key.toLowerCase() === 'z') kind = event.shiftKey ? 'redo' : 'undo';
  else if (modified && event.key.toLowerCase() === 'y') kind = 'redo';
  else if (!modified && !event.altKey && !event.shiftKey) {
    if (['Delete', 'Backspace'].includes(event.key) && selected) kind = 'delete';
    else if (['ArrowLeft', 'ArrowUp', 'PageUp'].includes(event.key)) kind = 'previous';
    else if (['ArrowRight', 'ArrowDown', 'PageDown'].includes(event.key)) kind = 'next';
  }
  if (kind) { event.preventDefault(); send({kind}); }
});
