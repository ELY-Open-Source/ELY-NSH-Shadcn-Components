import { calm, clamp, onFrame, Spring } from "../clock.ts";
import copy from "../copy.json";
import { exhibit } from "../light/bench.ts";
import { GLASS, measure, outline, type Digit } from "../light/scene.ts";
import { Surface } from "../surface.ts";

const TEXT = "360";
/** Where the beam meets the digits, in their height: the same picture on every screen. */
const ENTRY = 0.325;
/** The height of the digits the panel's widths are meant for. */
const NOMINAL = 456;
/** How far the light has gone when the whole screen is lit, and how long it takes to get there. */
const REACH = 9000;
const FLIGHT = 2600;
/** The length of a pulse, and how fast it goes in points a millisecond. */
const PULSE = 110;
const SPEED = 0.9;

const hero = document.querySelector<HTMLElement>("#hero")!;
const frame = hero.querySelector<HTMLElement>(".numerals")!;
const drawing = frame.querySelector("svg")!;

/** What the panel's controls set; the beam follows them as if it had weight. */
const settings = { angle: new Spring(6, 90, 17), width: new Spring(7, 90, 17), glass: 0 };

let started = performance.now();
let pulse: number | null = null;

// The controls are the library's own, live; `pulse` sends one short flash through the glass instead of the steady beam.
const panel = new Surface(hero.querySelector(".panel")!, "light", copy.hero_panel_a11y, "clear", ({ angle, width, glass, pulse: fired }) => {
  if (typeof angle === "number") settings.angle.target = angle;
  if (typeof width === "number") settings.width.target = width;
  if (typeof glass === "number") settings.glass = glass;
  if (fired) pulse = performance.now();
});

const lens = { x: new Spring(0, 170, 22), y: new Spring(0, 170, 22), size: new Spring(0, 150, 20) };
let digits: { digit: Digit; x: number; y: number; height: number }[] = [];

/** Sets the digits as large as their frame allows, and draws their outlines. */
function set() {
  const { width, height } = frame.getBoundingClientRect();
  const size = Math.min(height, width / measure(TEXT, 1));
  let x = (width - measure(TEXT, size)) / 2;
  digits = [...TEXT].map((digit) => {
    const placed = { digit: digit as Digit, x, y: (height + size) / 2, height: size };
    x += measure(digit, size);
    return placed;
  });
  drawing.innerHTML = `${digits.map(({ digit, x, y, height }) => `<path d="${outline(digit, x, y, height)}"/>`).join("")}<circle r="0"/>`;
}
set();
new ResizeObserver(set).observe(frame);

const bead = () => drawing.querySelector("circle")!;
hero.addEventListener("pointermove", ({ pageX, pageY }) => {
  if (lens.size.target === 0) [lens.x.value, lens.y.value] = [pageX, pageY];
  [lens.x.target, lens.y.target, lens.size.target] = [pageX, pageY, 34];
});
hero.addEventListener("pointerleave", () => (lens.size.target = 0));

onFrame((_, delta) => {
  for (const spring of [...Object.values(lens), settings.angle, settings.width]) spring.step(delta);
  const { left, top } = frame.getBoundingClientRect();
  bead().setAttribute("transform", `translate(${lens.x.value - left} ${lens.y.value - top - scrollY})`);
  bead().setAttribute("r", String(Math.max(0, lens.size.value)));
});

/** The part of the light's way to show now. */
function shown(now: number): [number, number] {
  if (pulse !== null) {
    const gone = (now - pulse) * SPEED;
    if (gone < REACH) return [gone - PULSE, gone];
    [pulse, started] = [null, now];
  }
  if (calm) return [0, 1e9];
  const share = clamp((now - started) / FLIGHT);
  return share < 1 ? [0, REACH * share ** 1.8] : [0, 1e9];
}

exhibit({
  element: hero,
  light(scene) {
    const { left, top } = frame.getBoundingClientRect();
    const [x, y] = [left, top + scrollY];
    for (const { digit, ...at } of digits) scene.digit(digit, x + at.x, y + at.y, at.height, settings.glass);
    for (const { left, top, width, height, radius } of panel.boxes()) scene.rectangle(left, top + scrollY, width, height, radius, GLASS.crown);
    const size = lens.size.value;
    if (size > 2) scene.rectangle(lens.x.value - size, lens.y.value - size, size * 2, size * 2, size, GLASS.crown);
    const [first] = digits;
    const angle = (settings.angle.value * Math.PI) / 180;
    const meets = { x: x + first.x, y: y + first.y - first.height * (1 - ENTRY) };
    const away = (meets.x + 40) / Math.cos(angle);
    scene.beam({
      x: meets.x - Math.cos(angle) * away,
      y: meets.y - Math.sin(angle) * away,
      angle,
      width: (settings.width.value * first.height) / NOMINAL,
      spread: 0.0015,
      shown: shown(performance.now()),
    });
  },
});
