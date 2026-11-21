await window.slideReady;
await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
if (document.documentElement.dataset.renderState !== "ready") throw new Error("Slide not ready");
const paper = document.querySelector(".slide");
const bounds = paper.getBoundingClientRect();
if (paper.offsetWidth !== 1280 || paper.offsetHeight !== 720) throw new Error("Wrong slide dimensions");
if (Math.abs(bounds.width / bounds.height - 16 / 9) > .001) throw new Error("Slide aspect ratio changed");
if (bounds.left < 0 || bounds.top < 0 || bounds.right > innerWidth || bounds.bottom > innerHeight) {
  throw new Error("Slide escaped the stage viewport");
}
if (document.querySelectorAll(".katex-mathml math").length !== 1) throw new Error("Equation is not typeset");
const fonts = [...document.fonts].filter(font => font.family.startsWith("KaTeX_") && font.status === "loaded");
if (!fonts.length) throw new Error("No bundled math fonts loaded");
const resources = performance.getEntriesByType("resource");
if (resources.some(resource => !resource.name.startsWith("lectern://app/"))) throw new Error("Unexpected external resource");
return `16:9 slide; equation typeset; ${fonts.length} math fonts; viewport ${innerWidth}×${innerHeight}`;
