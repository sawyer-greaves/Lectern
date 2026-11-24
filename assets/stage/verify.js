await window.slideReady;
await window.afterPaint();
if (document.documentElement.dataset.renderState !== "ready") throw new Error("Slide not ready");
const expected = JSON.parse(expectedJson);
const paper = document.querySelector(".slide");
const bounds = paper.getBoundingClientRect();
if (paper.offsetWidth !== expected.width || paper.offsetHeight !== expected.height) throw new Error("Wrong slide dimensions");
// Compare the real DOM paper with the native thumbnail crop, including ruler space.
if ([bounds.left,bounds.top,bounds.width,bounds.height].some((value,i)=>Math.abs(value-expected.crop[i])>1)) throw new Error("Native thumbnail crop differs from the paper");
if (Math.abs(bounds.width / bounds.height - 16 / 9) > .001) throw new Error("Slide aspect ratio changed");
if (bounds.left < 0 || bounds.top < 0 || bounds.right > innerWidth || bounds.bottom > innerHeight) throw new Error("Slide escaped the stage viewport");
const elements = [...document.querySelectorAll("[data-rect]")];
if (elements.length !== expected.elements.length) throw new Error("The rendered element count differs from the deck");
for (const [index, element] of elements.entries()) {
  const saved = expected.elements[index];
  if (element.dataset.id !== saved.id) throw new Error("The rendered element IDs or stacking differ from the deck");
  const rect = [saved.rect.x, saved.rect.y, saved.rect.width, saved.rect.height];
  const style = getComputedStyle(element);
  const actual = [style.left, style.top, style.width, style.height].map(parseFloat);
  if (actual.some((value, index) => Math.abs(value - rect[index]) > .02)) throw new Error(`Position mismatch: ${element.dataset.id}`);
  if (saved.figure) {
    const image = element.querySelector('img.linked-figure');
    const placeholder = element.querySelector('.figure-placeholder');
    if (image ? (image.dataset.asset !== saved.figure || !image.complete || !image.naturalWidth) : (!placeholder || placeholder.dataset.asset !== saved.figure)) throw new Error('Figure preview differs from the deck');
  }
}
const equations = document.querySelectorAll("[data-equation]").length;
if (document.querySelectorAll(".katex-mathml math").length !== equations) throw new Error("Equation is not typeset");
const fonts = [...document.fonts].filter(font => font.family.startsWith("KaTeX_") && font.status === "loaded");
if (equations && !fonts.length) throw new Error("No bundled math fonts loaded");
const resources = performance.getEntriesByType("resource");
if (resources.some(resource => !resource.name.startsWith("lectern://app/"))) throw new Error("Unexpected external resource");
return `16:9 slide; ${document.querySelectorAll("[data-rect]").length} element rectangles preserved; ${equations} equations; ${fonts.length} math fonts; viewport ${innerWidth}×${innerHeight}`;
