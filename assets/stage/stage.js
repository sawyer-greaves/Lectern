"use strict";
const slide = document.querySelector(".slide");
const fitSlide = () => {
  const scale = Math.max(0.01, Math.min((innerWidth - 64) / slide.offsetWidth, (innerHeight - 64) / slide.offsetHeight));
  slide.style.transform = `translate(-50%, -50%) scale(${scale})`;
};
new ResizeObserver(fitSlide).observe(document.documentElement);
fitSlide();

// Native code awaits this promise; no JavaScript-to-native edit bridge exists.
window.slideReady = (async () => {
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
})();
