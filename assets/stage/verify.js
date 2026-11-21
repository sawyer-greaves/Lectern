await window.slideReady;
await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
if (document.documentElement.dataset.renderState !== "ready") throw new Error("Slide not ready");
const paper = document.querySelector(".slide");
const bounds = paper.getBoundingClientRect();
if (paper.offsetWidth !== +paper.dataset.width || paper.offsetHeight !== +paper.dataset.height) throw new Error("Wrong slide dimensions");
if (Math.abs(bounds.width / bounds.height - 16 / 9) > .001) throw new Error("Slide aspect ratio changed");
if (bounds.left < 0 || bounds.top < 0 || bounds.right > innerWidth || bounds.bottom > innerHeight) throw new Error("Slide escaped the stage viewport");
for (const element of document.querySelectorAll("[data-rect]")) {
  const expected = element.dataset.rect.split(",").map(Number);
  const style = getComputedStyle(element);
  const actual = [style.left, style.top, style.width, style.height].map(parseFloat);
  if (actual.some((value, index) => Math.abs(value - expected[index]) > .02)) throw new Error(`Position mismatch: ${element.dataset.id}`);
}
const equations = document.querySelectorAll("[data-equation]").length;
if (document.querySelectorAll(".katex-mathml math").length !== equations) throw new Error("Equation is not typeset");
const fonts = [...document.fonts].filter(font => font.family.startsWith("KaTeX_") && font.status === "loaded");
if (equations && !fonts.length) throw new Error("No bundled math fonts loaded");
const resources = performance.getEntriesByType("resource");
if (resources.some(resource => !resource.name.startsWith("lectern://app/"))) throw new Error("Unexpected external resource");
return `16:9 slide; ${document.querySelectorAll("[data-rect]").length} element rectangles preserved; ${equations} equations; ${fonts.length} math fonts; viewport ${innerWidth}×${innerHeight}`;
