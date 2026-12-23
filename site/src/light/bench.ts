import { onFrame } from "../clock.ts";
import { linear, onTheme } from "../theme.ts";
import { Scene } from "./scene.ts";
import { colors } from "./spectrum.json";
import { LightTable } from "./table.ts";

/** A part of the page with glass and light of its own, both added to the scene in points of the page. */
export interface Exhibit {
  element: HTMLElement;
  light(scene: Scene): void;
}

/** The light table under the page, or null where the browser cannot draw it. */
export const table = light();

const exhibits: Exhibit[] = [];

function light() {
  const canvas = document.querySelector<HTMLCanvasElement>("#light")!;
  try {
    return new LightTable(canvas, unlit);
  } catch (error) {
    console.warn(error);
    unlit();
    return null;
  }
}

/** Makes the page whole without its light: its digits hold the spectrum instead. */
function unlit() {
  document.documentElement.classList.add("unlit");
  const some = colors.filter((_, i) => i % 20 === 0);
  document.querySelector("#spectrum-paint")!.innerHTML = some.map((color, i) => `<stop offset="${i / (some.length - 1)}" stop-color="${color}"/>`).join("");
  document.documentElement.style.setProperty("--fan", `conic-gradient(from 90deg, ${some.join()})`);
}

/** Puts `exhibit` in the light while it is on screen. */
export const exhibit = (exhibit: Exhibit) => exhibits.push(exhibit);

/** What is to be read over the light. */
const words = document.querySelectorAll<HTMLElement>("[data-quiet]");

const same = (a: Float32Array, b: Float32Array) => a.length === b.length && a.every((number, i) => number === b[i]);

if (table) {
  let [shapes, beams] = [new Float32Array(), new Float32Array()];
  onTheme((_, scheme) => table.color(linear("background"), scheme === "dark"));
  onFrame(() => {
    const [width, height] = [document.documentElement.clientWidth, innerHeight];
    table.resize(width, height, Math.min(devicePixelRatio, 2));
    const scene = new Scene();
    for (const { element, light } of exhibits) {
      const { top, bottom } = element.getBoundingClientRect();
      if (bottom > -height * 0.2 && top < height * 1.2) light(scene);
    }
    table.view(0, scrollY, width, height);
    table.hush([...words].map((element) => element.getBoundingClientRect()).filter(({ top, bottom }) => bottom > 0 && top < height));
    const next = { shapes: scene.shapes, beams: scene.beams };
    if (!same(shapes, next.shapes)) table.shapes((shapes = next.shapes));
    if (!same(beams, next.beams)) table.beams((beams = next.beams), scene.power);
    table.frame();
  });
  document.addEventListener("visibilitychange", () => table.run(!document.hidden));
}
