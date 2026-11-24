"use strict";
// Each expression gets its own macro scope: \gdef cannot change another object.
(() => {
  const message = error => String(error.message || error)
    .replace(/^KaTeX parse error:\s*/, '').replace(/\s+at (?:position \d+|end of input):[\s\S]*$/, '').split('\n')[0].slice(0, 200);
  const options = (macros, displayMode) => ({displayMode, throwOnError:true,
    trust:false, strict:'error', output:'htmlAndMathml', macros:{...macros}, maxExpand:1000, maxSize:100});
  function render(target, source, macros, displayMode) {
    target.classList.remove('math-error'); target.removeAttribute('title'); target.removeAttribute('aria-invalid');
    try { katex.render(source, target, options(macros,displayMode)); return null; }
    catch (error) {
      const detail = message(error);
      target.classList.add('math-error'); target.setAttribute('aria-invalid','true');
      target.title = detail; target.textContent = `Equation: ${detail}`;
      return detail;
    }
  }
  function displaySource(source) {
    if(!source.includes('\n')||source.includes('\\begin{'))return source;
    return '\\begin{aligned}'+source.split('\n').join('\\\\\n')+'\\end{aligned}';
  }
  function renderAll(root, macros) {
    let errors = 0;
    for (const target of root.querySelectorAll('[data-equation]')) {
      if (render(target,target.dataset.multiline==='true'?displaySource(target.dataset.equation):target.dataset.equation,macros,target.dataset.display !== 'false')) errors++;
      target.getBoundingClientRect(); // Request used fonts before awaiting document.fonts.ready.
    }
    return errors;
  }
  globalThis.LecternMath = {message,options,displaySource,render,renderAll};
})();
