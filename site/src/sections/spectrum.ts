import { Scene } from "three";
import components from "../../../manifest.json";
import { calm, clamp, lenis, onFrame, Spring } from "../clock.ts";
import copy from "../copy.json";
import colors from "../light/spectrum.json";
import { need, WIDE } from "../space/fit.ts";
import { Pane } from "../space/pane.ts";
import { renderer, show, type Show } from "../space/space.ts";
import { near, Surface, type Heard } from "../surface.ts";
import { onTheme } from "../theme.ts";
import engravings from "./plates.webp?url";
import { COUNT, Ring, STRIP } from "./ring.ts";

/** The points of scrolling and of dragging from one component to the next; the stylesheet gives the section its height by the first. */
const STEP = 14;
const PULL = 9;
/** How long the ring rests before the plate in front comes alive, and how long that takes, in milliseconds. */
const REST = 130;
const DEVELOP = 620;
const FIRST = 380;

const section = document.querySelector<HTMLElement>("#spectrum")!;
const place = section.querySelector<HTMLElement>(".still")!;
const slot = section.querySelector<HTMLElement>(".slot")!;
const scale = section.querySelector<HTMLElement>(".scale")!;
const ruler = scale.querySelector("canvas")!;
const words = [...section.querySelectorAll<HTMLElement>(".words, .reading")];
const reading = Object.fromEntries([...section.querySelectorAll<HTMLElement>("[data-reading]")].map((element) => [element.dataset.reading!, element]));

const fill = (text: string, values: Record<string, string | number>) => text.replace(/\{(\w+)\}/g, (_, key: string) => String(values[key]));

/** Where the ring is asked to be, in components from the first. */
const wanted = () => clamp(-section.getBoundingClientRect().top / STEP, 0, COUNT - 1);

/** Scrolls to component `index`. */
function go(index: number, immediate = false) {
  const top = section.getBoundingClientRect().top + scrollY + clamp(index, 0, COUNT - 1) * STEP;
  if (lenis) lenis.scrollTo(top, { immediate });
  else scrollTo(0, top);
}

const at = new Spring(0, 190, 26);
let last = 0;
let moved = 0;
let asked = 0;
let shown = -1;
let developed = 0;
let read = -1;
let pane: Pane | null = null;
let surface: Surface | null = null;

/** Gives the app the room its component needs, once it shows. */
const heard: Heard = ({ shown: number }) => {
  const index = components.findIndex((component) => component.number === number);
  if (index !== asked) return;
  shown = index;
  developed = 0;
  const stage = surface?.frame.contentDocument?.querySelector<HTMLElement>("[data-testid=stage]");
  if (pane && stage) room(need(stage, ...points()));
};

/** The points of the app on a plate of the slot's size. */
function points(): [number, number] {
  const { width, height } = slot.getBoundingClientRect();
  const wide = Math.min(WIDE, Math.max(320, Math.round(width)));
  return [wide, Math.round((wide * height * (1 - STRIP)) / width)];
}
const room = (more: number) => pane?.resize(...(points().map((length) => Math.round(length * more)) as [number, number]));

/** Moves the ring on and brings the plate in front alive when it rests. */
function advance(now: number, delta: number) {
  const wish = wanted();
  if (Math.abs(wish - last) > 0.02) moved = now;
  last = wish;
  const resting = now - moved > REST;
  at.target = resting || calm ? Math.round(wish) : wish;
  const before = at.value;
  at.step(delta);
  const index = clamp(Math.round(at.value), 0, COUNT - 1);
  const settled = resting && Math.abs(at.value - index) < 0.02;
  if (settled && asked !== index) {
    [asked, shown, developed] = [index, -1, 0];
    room(1);
    surface?.set({ page: components[index].number });
  }
  if (shown === asked) developed = calm ? 1 : Math.min(1, developed + delta / DEVELOP);
  if (pane) pane.live = settled && shown === index && developed > 0.8 && grabbed === null;
  tell(index, settled);
  return ((at.value - before) / delta) * 1000;
}

/** Writes what is in front. */
function tell(index: number, settled: boolean) {
  const { name, number, description } = components[index];
  if (read !== index) {
    read = index;
    reading.nm.textContent = String(FIRST + index);
    reading.name.textContent = name;
    reading.description.textContent = description;
    (reading.open as HTMLAnchorElement).href = `/gallery/#${number}`;
    reading.open.textContent = fill(copy.spectrum_open, { name });
    section.style.setProperty("--hue", colors[index]);
  }
  scale.style.setProperty("--at", String(at.value / (COUNT - 1)));
  if (settled && scale.ariaValueNow !== String(index + 1)) {
    scale.ariaValueNow = String(index + 1);
    scale.ariaValueText = fill(copy.spectrum_a11y, { name, nm: FIRST + index, n: index + 1 });
  }
}

/** Draws the ruler: a line for each nanometer, or for as many as stand apart, in its color. */
function rule() {
  const ratio = Math.min(devicePixelRatio, 2);
  const { width, height } = ruler.getBoundingClientRect();
  [ruler.width, ruler.height] = [width * ratio, height * ratio];
  const pen = ruler.getContext("2d")!;
  const line = Math.max(1, Math.round(ratio));
  const every = [1, 2, 5, 10].find((step) => (step * ruler.width) / COUNT > line * 2.5) ?? 10;
  for (let i = 0; i < COUNT; i++) {
    const nm = FIRST + i;
    if (nm % every) continue;
    const long = nm % 50 === 0 ? 1 : nm % 10 === 0 ? 0.62 : 0.36;
    pen.fillStyle = colors[i];
    pen.fillRect(Math.round((i / (COUNT - 1)) * (ruler.width - line)), ruler.height * (1 - long), line, ruler.height * long);
  }
}

// The ruler is the ring's handle for the keyboard, and takes a drag along it.
scale.addEventListener("keydown", (event) => {
  const steps: Record<string, number> = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1, PageUp: 10, PageDown: -10, Home: -COUNT, End: COUNT };
  if (!(event.key in steps)) return;
  event.preventDefault();
  go(Math.round(wanted()) + steps[event.key]);
});
const along = ({ clientX }: PointerEvent) => {
  const { left, width } = scale.getBoundingClientRect();
  go(Math.round(((clientX - left) / width) * (COUNT - 1)));
};
scale.addEventListener("pointerdown", (event) => {
  scale.setPointerCapture(event.pointerId);
  along(event);
});
scale.addEventListener("pointermove", (event) => scale.hasPointerCapture(event.pointerId) && along(event));

// The ring itself is dragged anywhere around the plate in front, and rolls on when let go.
let grabbed: { x: number; index: number; speed: number; time: number } | null = null;
addEventListener("pointerdown", (event) => {
  const { top, bottom } = place.getBoundingClientRect();
  const free = event.target === document.documentElement || event.target === document.body;
  if (!free || event.button !== 0 || event.clientY < top || event.clientY > bottom || section.getBoundingClientRect().bottom < innerHeight) return;
  grabbed = { x: event.clientX, index: wanted(), speed: 0, time: event.timeStamp };
  document.documentElement.classList.add("grabbing");
});
addEventListener("pointermove", (event) => {
  if (!grabbed) return;
  const index = grabbed.index - (event.clientX - grabbed.x) / PULL;
  const passed = Math.max(1, event.timeStamp - grabbed.time);
  grabbed = { x: event.clientX, index, speed: grabbed.speed * 0.6 + ((index - grabbed.index) / passed) * 0.4, time: event.timeStamp };
  go(index, true);
});
for (const end of ["pointerup", "pointercancel"] as const)
  addEventListener(end, () => {
    if (!grabbed) return;
    go(Math.round(grabbed.index + grabbed.speed * 260));
    grabbed = null;
    document.documentElement.classList.remove("grabbing");
  });

new ResizeObserver(rule).observe(ruler);

if (renderer) {
  const scene = new Scene();
  const [turnX, turnY] = [new Spring(0, 60, 14), new Spring(0, 60, 14)];
  let over = false;
  addEventListener("pointermove", ({ clientX, clientY }) => {
    const { left, right, top, bottom } = slot.getBoundingClientRect();
    // It holds still under the pointer, where there is something to use.
    over = clientX > left && clientX < right && clientY > top && clientY < bottom;
    [turnX.target, turnY.target] = over ? [0, 0] : [((clientY / innerHeight) * 2 - 1) * 0.05, ((clientX / innerWidth) * 2 - 1) * 0.09];
  });
  const part: Show = { place, scene, panes: [], frame: () => {} };
  near(section, () => {
    pane = new Pane(components[0].number, copy.spectrum_title, heard);
    surface = pane.surface;
    part.panes.push(pane);
    room(1);
    const ring = new Ring(pane.picture);
    ring.engrave(engravings).catch(console.error);
    scene.add(ring.group);
    ring.group.add(pane.stand);
    onTheme((_, scheme) => ring.color(getComputedStyle(document.documentElement).getPropertyValue("--card").trim(), scheme === "dark"));
    part.frame = (now, delta, box) => {
      const { left, top, width, height } = slot.getBoundingClientRect();
      ring.resize(width, height);
      ring.hush(words.map((element) => element.getBoundingClientRect()), innerHeight, renderer!.getPixelRatio());
      const speed = advance(now, delta);
      for (const spring of [turnX, turnY]) spring.step(delta);
      ring.group.position.set(left + width / 2 - box.left - box.width / 2, box.top + box.height / 2 - top - height / 2, 0);
      ring.group.rotation.set(turnX.value, turnY.value, 0);
      [pane!.width, pane!.height] = [width, height * (1 - STRIP)];
      pane!.stand.position.y = (height * STRIP) / 2;
      ring.turn(at.value, speed, shown, developed, (index) => [components[index].number, `${FIRST + index} nm`]);
    };
  });
  show(part);
} else {
  near(section, () => {
    surface = new Surface(slot, components[0].number, copy.spectrum_title, heard, "specimen");
    onFrame((now, delta) => {
      const { top, bottom } = place.getBoundingClientRect();
      if (bottom > 0 && top < innerHeight) advance(now, delta);
    });
  });
}
