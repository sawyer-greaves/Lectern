"use strict";
// Source offsets are UTF-16, matching DOM Selection and beforeinput. DOM nodes
// are views only: every mutation edits source and sends a bounded Rust request.
(() => {
  function mathEnd(source, start) {
    let end = source.indexOf('$', start);
    while (end >= 0 && (source.slice(0,end).match(/\\+$/)?.[0].length || 0) % 2) end = source.indexOf('$',end+1);
    return end > start && !source.slice(start,end).includes('\n') && !source.startsWith('$$',end) ? end : -1;
  }
  function closingMarker(source, start, marker) {
    if (marker === '$') return mathEnd(source,start);
    if (marker === '`') return source.indexOf(marker,start);
    for (let i = start; i < source.length; i++) {
      if (source.startsWith(marker,i)) return i;
      if (source.startsWith('\\$',i) || source.startsWith('$$',i)) { i++; continue; }
      if (source[i] === '$') { const end = mathEnd(source,i+1); if (end >= 0) i = end; }
      else if (source[i] === '`') { const end = source.indexOf('`',i+1); if (end >= 0) i = end; }
    }
    return -1;
  }
  function tokens(source, base = 0, depth = 0) {
    if (depth > 8) return [{type:'text', text:source, start:base, end:base+source.length}];
    const output = [];
    let i = 0, plain = 0;
    while (i < source.length) {
      if (source.startsWith('\\$',i)) {
        if (i > plain) output.push({type:'text',text:source.slice(plain,i),start:base+plain,end:base+i});
        output.push({type:'text',text:'$',start:base+i,end:base+i+2});
        i += 2; plain = i; continue;
      }
      if(source.startsWith('\\\\',i)){i+=2;continue;}
      const cite=/^\\cite\{([^{}\n]{1,8192})\}/u.exec(source.slice(i));
      if(cite&&cite[1].split(',').length<=32&&cite[1].split(',').every(k=>/^[\p{L}\p{N}_.:/+\-]{1,256}$/u.test(k.trim()))){
        if(i>plain)output.push({type:'text',text:source.slice(plain,i),start:base+plain,end:base+i});
        output.push({type:'cite',text:cite[0],keys:cite[1].split(',').map(k=>k.trim()),start:base+i,end:base+i+cite[0].length,children:[{type:'text',text:cite[0],start:base+i,end:base+i+cite[0].length}]});i+=cite[0].length;plain=i;continue;
      }
      if (source.startsWith('$$',i)) { i += 2; continue; }
      const marker = ['***','**','*','`','$'].find(marker => source.startsWith(marker, i));
      const end = marker ? closingMarker(source,i+marker.length,marker) : -1;
      if (marker && end > i+marker.length) {
        if (i > plain) output.push({type:'text', text:source.slice(plain,i), start:base+plain, end:base+i});
        const inner = source.slice(i+marker.length,end);
        output.push({type:marker, start:base+i, end:base+end+marker.length,
          children:['`','$'].includes(marker) ? [{type:'text',text:inner,start:base+i+1,end:base+end}] : tokens(inner,base+i+marker.length,depth+1)});
        i = end+marker.length; plain = i;
      } else i++;
    }
    if (plain < source.length || !output.length) output.push({type:'text',text:source.slice(plain),start:base+plain,end:base+source.length});
    return output;
  }
  function toggle(source, a, b, marker) {
    if(marker==='$$'||marker==='```'||(marker==='`'&&source.slice(a,b).includes('\n')))return blockToggle(source,a,b,marker==='`'?'```':marker);
    const before = source.slice(0,a), after = source.slice(b);
    const boldBoundary = marker === '*' && before.endsWith('**') && !before.endsWith('***');
    if (!boldBoundary && before.endsWith(marker) && after.startsWith(marker)) {
      return {source:before.slice(0,-marker.length)+source.slice(a,b)+after.slice(marker.length), a:a-marker.length,b:b-marker.length};
    }
    return {source:before+marker+source.slice(a,b)+marker+after,a:a+marker.length,b:b+marker.length};
  }
  // Blocks retain UTF-16 source ranges; rendering never becomes document state.
  function blocks(source) {
    const lines=source.split('\n'), offsets=[];let at=0;for(const line of lines){offsets.push(at);at+=line.length+1;}
    const result=[];
    for(let i=0;i<lines.length;i++) {
      const clean=lines[i].trim(), marker=clean==='$$'?'$$':/^```[\w+-]{0,32}$/.test(clean)?'```':null;
      let end=marker?lines.findIndex((line,n)=>n>i&&line.trim()===marker):-1;
      if(marker&&end<0){result.push({type:'literal-block',marker,start:offsets[i],end:source.length,contentStart:offsets[i],contentEnd:source.length,text:source.slice(offsets[i])});break;}
      if(marker&&end>=0) {
        result.push({type:marker==='$$'?'display-math':'code-block',start:offsets[i],end:offsets[end]+lines[end].length,
          contentStart:offsets[i]+lines[i].length+1,contentEnd:Math.max(offsets[i]+lines[i].length+1,offsets[end]-1),text:lines.slice(i+1,end).join('\n')});
        i=end;continue;
      }
      const prefix=/^([ \t]*)(?:- |\* )(?:\[([ xX])\] )?/.exec(lines[i]);
      const depth=prefix?[...prefix[1]].reduce((n,c)=>n+(c==='\t'?2:1),0)/2:0;
      result.push({type:'line',start:offsets[i],end:offsets[i]+lines[i].length,text:lines[i],prefix:depth<=8?prefix:null,depth:Math.min(8,Math.floor(depth))});
    }
    return result;
  }
  function blockToggle(source,a,b,marker) {
    const before=source.slice(0,a),after=source.slice(b),open=marker+'\n',close='\n'+marker;
    if(before.endsWith(open)&&after.startsWith(close))return {source:before.slice(0,-open.length)+source.slice(a,b)+after.slice(close.length),a:a-open.length,b:b-open.length};
    const prefix=(before&&!before.endsWith('\n')?'\n':'')+open;
    const suffix=close+(after&&!after.startsWith('\n')?'\n':'');
    return {source:before+prefix+source.slice(a,b)+suffix+after,a:a+prefix.length,b:b+prefix.length};
  }
  function indent(source,a,b,outdent=false) {
    const lo=Math.min(a,b),hi=Math.max(a,b),start=lo===0?0:source.lastIndexOf('\n',lo-1)+1;
    const code=blocks(source).some(x=>(x.type==='code-block'||(x.type==='literal-block'&&x.marker==='```'))&&lo>=x.contentStart&&hi<=x.contentEnd);
    const unit=code?'\t':'  ';
    const lineEnd=source.indexOf('\n',lo),line=source.slice(start,lineEnd<0?source.length:lineEnd);
    if(!outdent&&lo===hi&&!/^\s*[-*] /.test(line))return {source:source.slice(0,lo)+unit+source.slice(hi),a:lo+unit.length,b:lo+unit.length};
    const final=hi>lo&&source[hi-1]==='\n'?hi-1:hi;
    const nl=source.indexOf('\n',final),end=nl<0?source.length:nl;
    let offset=start,deltaA=0,deltaB=0;
    const text=source.slice(start,end).split('\n').map(line=>{
      const removed=outdent?((code?/^(?:\t| {1,4})/:/^(?:\t| {1,2})/).exec(line)?.[0].length||0):0;
      const added=outdent?'':unit;
      if(a>=offset)deltaA+=added.length-Math.min(removed,a-offset);
      if(b>=offset)deltaB+=added.length-Math.min(removed,b-offset);
      offset+=line.length+1;return added+line.slice(removed);
    }).join('\n');
    return {source:source.slice(0,start)+text+source.slice(end),a:a+deltaA,b:b+deltaB};
  }

  function visibleOffset(source, offset) {
    const positions = [];
    function append(parts) { for (const part of parts) {
      if (part.type === 'text') for (let i=0;i<part.text.length;i++) positions.push(part.start+i);
      else append(part.children);
    } }
    const parts=blocks(source);let group=[];
    const flush=()=>{const listed=group.some(x=>x.prefix);for(let n=0;n<group.length;n++){const line=group[n],prefix=line.prefix?.[0]||'';if(line.prefix?.[2]!==undefined)positions.push(line.start);append(tokens(line.text.slice(prefix.length),line.start+prefix.length));if(!listed&&n<group.length-1)positions.push(line.end);}group=[];};
    for(const part of parts){if(part.type==='line')group.push(part);else{flush();for(let i=0;i<part.text.length;i++)positions.push(part.contentStart+i);}}flush();
    return positions[offset] ?? source.length;
  }
  // Noneditable KaTeX spans are atomic to the browser's native arrow movement.
  // Cross their boundaries in source coordinates, then paint editable LaTeX.
  function expressions(source){
    const output=[];const scan=parts=>{for(const t of parts){if(t.type==='$')output.push({source:t.children[0].text,offset:t.start+1});else if(t.children)scan(t.children);}};
    for(const b of blocks(source)){if(b.type==='display-math')output.push({source:b.text,offset:b.contentStart});else if(b.type==='line')scan(tokens(b.text,b.start));}
    return output;
  }
  function mathArrow(source, focus, backwards) {
    function find(parts) {
      for (const part of parts) {
        if (part.type === '$' && (backwards ? focus > part.start && focus <= part.end : focus >= part.start && focus < part.end)) return part;
        const nested = part.children && find(part.children); if (nested) return nested;
      }
      return null;
    }
    if (!find(tokens(source)) && !blocks(source).some(x=>x.type==='display-math'&&(backwards?focus>x.start&&focus<=x.end:focus>=x.start&&focus<x.end))) return null;
    const character = backwards ? [...source.slice(0,focus)].at(-1) : [...source.slice(focus)][0];
    return focus + (backwards ? -1 : 1) * (character?.length || 0);
  }
  function create(root, initial, changed, finish) {
    let source = initial, a = 0, b = 0, rendering = false, disposed = false, composition = null;
    let nodes = [], maps = new WeakMap(), expectedSelection = null;
    const undo = [], redo = [];
    root.contentEditable = 'true'; root.spellcheck = false;
    root.setAttribute('role','textbox'); root.setAttribute('aria-multiline','true');
    root.setAttribute('aria-label','Rich text · Ctrl+Enter finishes, Escape cancels, Tab indents, Ctrl+Tab leaves editing');
    const valid = text => !text.includes('\0') && new TextEncoder().encode(text).length <= 100000;
    const snapshot = () => ({source,a,b});
    function leaf(parent, text, start, end = start+text.length) {
      const node = document.createTextNode(text || '\u200b');
      parent.append(node);
      const positions = text.length === end-start ? Array.from({length:node.length+1},(_,i)=>start+Math.min(i,text.length))
        : [start,...Array.from({length:node.length},()=>end)];
      maps.set(node, positions); nodes.push(node);
    }
    function syntax(parent, text, start) {
      const span = document.createElement('span'); span.className = 'md-syntax';
      parent.append(span); leaf(span,text,start);
    }
    const active = token => (b > token.start && b < token.end) || (a !== b && Math.min(a,b) < token.end && Math.max(a,b) > token.start);
    function paint(parent, parts) {
      for (const token of parts) {
        if (token.type === 'text') { leaf(parent,token.text,token.start,token.end); continue; }
        const marker = token.type;
        if(marker==='cite'){
          if(active(token)){leaf(parent,token.text,token.start,token.end);}else{
            const labels=JSON.parse(document.querySelector('.slide').dataset.citationLabels||'{}');
            const label=labels[token.keys.join(',')]||token.keys.map(k=>labels[k]||`[?${k}]`).join(', ');const span=document.createElement('span');span.className='citation';parent.append(span);leaf(span,label,token.start,token.end);
          }continue;
        }
        if (marker === '$') {
          if (active(token)) {
            syntax(parent,'$',token.start); leaf(parent,token.children[0].text,token.start+1,token.end-1); syntax(parent,'$',token.end-1);
          } else {
            leaf(parent,'\u200b',token.start,token.start);
            const preview = document.createElement('span'); preview.className = 'math-preview'; preview.contentEditable = 'false'; parent.append(preview);
            LecternMath.render(preview,token.children[0].text,JSON.parse(document.querySelector('.slide').dataset.macros),false);
            const walker = document.createTreeWalker(preview,NodeFilter.SHOW_TEXT);
            while (walker.nextNode()) {
              const node = walker.currentNode;
              maps.set(node,Array.from({length:node.length+1},()=>token.start+1)); nodes.push(node);
            }
            // Boundary anchors let arrows enter/leave an atomic rendered equation.
            leaf(parent,'\u200b',token.end,token.end);
          }
          continue;
        }
        if (active(token)) syntax(parent,marker,token.start);
        let tag = marker === '`' ? 'code' : marker === '*' ? 'em' : 'strong';
        let element = document.createElement(tag); parent.append(element);
        if (marker === '***') { const italic = document.createElement('em'); element.append(italic); element = italic; }
        paint(element,token.children);
        if (active(token)) syntax(parent,marker,token.end-marker.length);
      }
    }
    function locate(offset) {
      let best = null, distance = Infinity;
      for (const node of nodes) {
        const positions = maps.get(node);
        for (let i = 0; i < positions.length; i++) {
          const delta = Math.abs(positions[i]-offset);
          if (delta < distance) { best = [node,i]; distance = delta; }
          if (delta === 0) return best;
        }
      }
      return best;
    }
    function position(node, offset) {
      if (!node || !root.contains(node)) return null;
      if (maps.has(node)) return maps.get(node)[Math.min(offset,node.length)];
      const child = node.childNodes[offset];
      if (child) {
        const first = nodes.find(leaf => child === leaf || child.contains(leaf));
        if (first) return maps.get(first)[0];
      }
      for (let i = nodes.length-1; i >= 0; i--) {
        if (node === root || node.contains(nodes[i])) return maps.get(nodes[i]).at(-1);
      }
      return null;
    }
    function read() {
      const selection = getSelection();
      if (expectedSelection && selection.anchorNode === expectedSelection[0] && selection.anchorOffset === expectedSelection[1]
          && selection.focusNode === expectedSelection[2] && selection.focusOffset === expectedSelection[3]) return true;
      expectedSelection = null;
      const start = position(selection.anchorNode,selection.anchorOffset), end = position(selection.focusNode,selection.focusOffset);
      if (start === null || end === null) return false;
      a = start; b = end; return true;
    }
    function render() {
      if (disposed || composition) return;
      rendering = true; nodes = []; maps = new WeakMap(); root.replaceChildren();
      const parts=blocks(source);
      if(parts.every(x=>x.type==='line'&&!x.prefix))paint(root,tokens(source));
      else for(const block of parts) {
        if(block.type!=='line') {
          const row=document.createElement('div');row.className='md-line';root.append(row);
          if(block.type==='literal-block'||active(block)) {if(block.type==='code-block'||block.marker==='```')row.classList.add('rich-code');leaf(row,source.slice(block.start,block.end),block.start,block.end);}
          else {
            leaf(row,'\u200b',block.start,block.start);
            const preview=document.createElement(block.type==='code-block'?'pre':'div');
            preview.className=block.type==='code-block'?'rich-code':'rich-display-math';preview.contentEditable='false';row.append(preview);
            if(block.type==='code-block')leaf(preview,block.text,block.contentStart,block.contentEnd);
            else {
              LecternMath.render(preview,LecternMath.displaySource(block.text),JSON.parse(document.querySelector('.slide').dataset.macros),true);
              const walker=document.createTreeWalker(preview,NodeFilter.SHOW_TEXT);while(walker.nextNode()){const node=walker.currentNode;maps.set(node,Array.from({length:node.length+1},()=>block.contentStart));nodes.push(node);}
            }
            leaf(row,'\u200b',block.end,block.end);
          }
          continue;
        }
        const row=document.createElement('div');row.className='md-line';root.append(row);
        const prefix=block.prefix?.[0]||'',task=block.prefix?.[2];
        if(prefix) {
          row.classList.add(task!==undefined?'md-task-line':'md-list-line');row.style.marginLeft=`${block.depth*1.4}em`;
          if((b>=block.start&&b<=block.end)||(a!==b&&Math.min(a,b)<=block.start&&Math.max(a,b)>block.start))syntax(row,prefix,block.start);
          else if(task!==undefined) {
            const box=document.createElement('span');box.className='task-check';box.setAttribute('role','checkbox');box.setAttribute('aria-checked',String(task!==' '));box.setAttribute('aria-disabled','true');row.append(box);
            leaf(box,task===' '?'☐':'☑',block.start,block.start+prefix.length);leaf(row,' ',block.start+prefix.length,block.start+prefix.length);
          }else leaf(row,'• ',block.start,block.start+prefix.length);
        }
        paint(row,tokens(block.text.slice(prefix.length),block.start+prefix.length));
      }
      const start = locate(a), end = locate(b);
      if (start && end && document.activeElement === root) {
        getSelection().setBaseAndExtent(...start,...end); expectedSelection = [...start,...end];
      }
      rendering = false;
    }
    function change(next, start, end = start, remember = true) {
      if (!valid(next)) { root.setAttribute('aria-invalid','true'); return; }
      root.removeAttribute('aria-invalid');
      if (remember && next !== source) { undo.push(snapshot()); if (undo.length > 50) undo.shift(); redo.length = 0; }
      source = next; a = start; b = end; render(); changed(source);
    }
    function replace(text, start = Math.min(a,b), end = Math.max(a,b)) {
      change(source.slice(0,start)+text+source.slice(end),start+text.length);
    }
    function step(back) {
      const stack = back ? undo : redo, other = back ? redo : undo;
      const state = stack.pop(); if (!state) return;
      other.push(snapshot()); change(state.source,state.a,state.b,false);
    }
    function boundary(offset, backwards) {
      if (globalThis.Intl?.Segmenter) {
        const segments = [...new Intl.Segmenter(undefined,{granularity:'grapheme'}).segment(source)].map(item=>item.index);
        segments.push(source.length);
        return backwards ? (segments.filter(index=>index<offset).at(-1) ?? 0) : (segments.find(index=>index>offset) ?? source.length);
      }
      const char = backwards ? [...source.slice(0,offset)].at(-1) : [...source.slice(offset)][0];
      return offset+(backwards?-1:1)*(char?.length || 0);
    }
    root.addEventListener('pointerdown', () => { expectedSelection = null; });
    root.addEventListener('beforeinput', event => {
      if (composition || event.isComposing) return;
      read();
      if (event.inputType === 'insertFromPaste') { event.preventDefault(); return; } // paste handles plain data
      event.preventDefault();
      const lo = Math.min(a,b), hi = Math.max(a,b);
      if (['insertText','insertReplacementText'].includes(event.inputType)) replace(event.data || '');
      else if (['insertParagraph','insertLineBreak'].includes(event.inputType)) replace('\n');
      else if (event.inputType.startsWith('delete')) {
        if (lo !== hi) replace('');
        else if (event.inputType.includes('Backward')) replace('',boundary(lo,true),lo);
        else replace('',hi,boundary(hi,false));
      } else if (event.inputType === 'historyUndo') step(true);
      else if (event.inputType === 'historyRedo') step(false);
    });
    root.addEventListener('paste', event => { event.preventDefault(); read(); replace(event.clipboardData.getData('text/plain')); });
    root.addEventListener('copy', event => { if (!read()) return; event.preventDefault(); event.clipboardData.setData('text/plain',source.slice(Math.min(a,b),Math.max(a,b))); });
    root.addEventListener('cut', event => { if (!read()) return; event.preventDefault(); event.clipboardData.setData('text/plain',source.slice(Math.min(a,b),Math.max(a,b))); replace(''); });
    root.addEventListener('compositionstart', () => { read(); composition = {source,a:Math.min(a,b),b:Math.max(a,b)}; });
    root.addEventListener('compositionend', event => {
      const before = composition; composition = null;
      if (before) { source = before.source; a = before.a; b = before.b; replace(event.data || ''); }
    });
    root.addEventListener('keydown', event => {
      read();
      if(event.key==='Tab'&&!event.altKey&&!event.metaKey){event.preventDefault();event.stopPropagation();if(event.ctrlKey){finish(true);return;}const next=indent(source,a,b,event.shiftKey);change(next.source,next.a,next.b);return;}
      if((event.ctrlKey||event.metaKey)&&event.key.toLowerCase()==='m'){event.preventDefault();event.stopPropagation();const next=toggle(source,Math.min(a,b),Math.max(a,b),event.shiftKey?'$$':'$');change(next.source,next.a,next.b);return;}
      if (!composition && !event.ctrlKey && !event.metaKey && !event.altKey && ['ArrowLeft','ArrowRight'].includes(event.key)
          && (a === b || event.shiftKey)) {
        const next = mathArrow(source,b,event.key === 'ArrowLeft');
        if (next !== null) {
          event.preventDefault(); event.stopPropagation();
          if (!event.shiftKey) a = next;
          b = next; render(); return;
        }
      }
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'a') {
        event.preventDefault(); event.stopPropagation(); a = 0; b = source.length; render(); return;
      }
      if ((event.ctrlKey || event.metaKey) && ['Home','End'].includes(event.key)) {
        event.preventDefault(); event.stopPropagation(); a = b = event.key === 'Home' ? 0 : source.length; render(); return;
      }
      if ((event.ctrlKey || event.metaKey) && ['b','i','z','y'].includes(event.key.toLowerCase())) {
        event.preventDefault(); event.stopPropagation();
        const key = event.key.toLowerCase();
        if (key === 'z' || key === 'y') step(key === 'z' && !event.shiftKey);
        else { const next = toggle(source,Math.min(a,b),Math.max(a,b),key === 'b' ? '**' : '*'); change(next.source,next.a,next.b); }
      } else if (event.key === 'Escape' || (event.key === 'Enter' && (event.ctrlKey || event.metaKey))) {
        event.preventDefault(); event.stopPropagation(); finish(event.key === 'Enter');
      }
    });
    const selectionChanged = () => {
      if (disposed || rendering || composition || document.activeElement !== root) return;
      const oldA = a, oldB = b;
      if (read() && (a !== oldA || b !== oldB)) render();
    };
    document.addEventListener('selectionchange',selectionChanged);
    render();
    return {
      root,
      refresh(){render();},
      format(marker) {read();const next=toggle(source,Math.min(a,b),Math.max(a,b),marker);change(next.source,next.a,next.b);root.focus();render();},
      get value() { return source; },
      set value(text) { change(text,Math.min(b,text.length)); },
      select(start,end = start) { a = start; b = end; root.focus(); render(); },
      focus() { root.focus(); render(); },
      destroy() { disposed = true; document.removeEventListener('selectionchange',selectionChanged); }
    };
  }
  globalThis.LecternInline = {tokens,toggle,blocks,indent,expressions,visibleOffset,mathArrow,create};
})();
