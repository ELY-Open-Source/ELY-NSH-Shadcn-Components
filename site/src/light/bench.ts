import { onFrame } from "../clock.ts";
import { linear, onTheme, scheme } from "../theme.ts";
import { Scene } from "./scene.ts";
import { colors } from "./spectrum.json";
import { LightTable } from "./table.ts";

/** A part of the page with glass and light of its own, both added to the scene in points of the page. */
export interface Exhibit {
  element: HTMLElement;
  light(scene: Scene): void;
}

const exhibits: Exhibit[] = [];

/** Puts `exhibit` in the light while it is on screen. */
export const exhibit = (exhibit: Exhibit) => exhibits.push(exhibit);

const root = document.documentElement;
const canvas = document.querySelector<HTMLCanvasElement>("#light")!;

/** What is to be read over the light. */
const words = document.querySelectorAll<HTMLElement>("[data-quiet]");

/** How long the page waits for its light before it does without, in milliseconds. */
const PATIENCE = 2500;

/** The light table under the page; none where the browser cannot draw it. */
let table: LightTable | null = null;
let patience = 0;

function light() {
  try {
    table = new LightTable(canvas, lit, unlit);
  } catch (error) {
    console.warn(error);
    return unlit();
  }
  patience = window.setTimeout(paint, PATIENCE);
  dye();
}

/** The light is there, however late. */
function lit() {
  clearTimeout(patience);
  canvas.hidden = false;
  root.classList.remove("unlit");
}

/** Puts the light out for good, or until the canvas is back. */
function unlit() {
  clearTimeout(patience);
  table?.close();
  table = null;
  canvas.hidden = true;
  paint();
}

/** Makes the page whole without its light: its digits hold the spectrum instead. */
function paint() {
  root.classList.add("unlit");
  const some = colors.filter((_, i) => i % 20 === 0);
  document.querySelector("#spectrum-paint")!.innerHTML = some.map((color, i) => `<stop offset="${i / (some.length - 1)}" stop-color="${color}"/>`).join("");
  root.style.setProperty("--fan", `conic-gradient(from 90deg, ${some.join()})`);
}

const dye = () => table?.color(linear("background"), scheme === "dark");

light();
canvas.addEventListener("webglcontextlost", (event) => {
  // Only so does the browser give the context back.
  event.preventDefault();
  unlit();
});
canvas.addEventListener("webglcontextrestored", light);
document.addEventListener("visibilitychange", () => table?.run(!document.hidden));
onTheme(dye);

onFrame(() => {
  if (!table) return;
  const [width, height] = [root.clientWidth, innerHeight];
  table.resize(width, height, Math.min(devicePixelRatio, 2));
  const scene = new Scene();
  for (const { element, light } of exhibits) {
    const { top, bottom } = element.getBoundingClientRect();
    if (bottom > -height * 0.2 && top < height * 1.2) light(scene);
  }
  table.view(0, scrollY, width, height);
  table.hush([...words].map((element) => element.getBoundingClientRect()).filter(({ top, bottom }) => bottom > 0 && top < height));
  table.shapes(scene.shapes);
  table.beams(scene.beams, scene.power);
  table.frame();
});
