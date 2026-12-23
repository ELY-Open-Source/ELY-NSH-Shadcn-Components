import { type PerspectiveCamera, Scene, Vector3 } from "three";
import { calm, clamp, lenis, mix, onFrame, Spring } from "../clock.ts";
import copy from "../copy.json";
import { grip } from "../grip.ts";
import { rgb } from "../space/glass.ts";
import { Pane } from "../space/pane.ts";
import { drawable, renderer, show, type Show } from "../space/space.ts";
import { near, Surface } from "../surface.ts";
import { around, colorOf, onTheme, setTheme, theme } from "../theme.ts";
import { HUES, Layers } from "./layers.ts";
import { Wheel } from "./wheel.ts";

/** The width of the card's page in points, and its height until the app has laid itself out; controls are taller for fingers. */
const WIDE = 408;
let tall = 434;
/** How far the opened card leans back and turns, in radians. */
const [LEAN, TURN] = [0.98, 0.6];
/** The wheel's inner radius in its outer one, and the part of the inside the card takes. */
const [INNER, ROOM] = [0.79, 0.93];
/** How long the wheel rests on a theme while nobody turns it, and how long new colors take to come down, in milliseconds. */
const STAY = 1900;
const WIPE = 560;
/** How long the wheel turns on at the speed it is let go with, how many filters at most, and how long it wears a theme at least while dragged. */
const ROLL = 260;
const FAR = 7;
const WORN = 140;

const bench = document.querySelector<HTMLElement>(".bench")!;
const [anatomy, themes] = [bench.querySelector<HTMLElement>("#anatomy")!, bench.querySelector<HTMLElement>("#themes")!];
const slot = anatomy.querySelector<HTMLElement>(".slot")!;
const rim = themes.querySelector<HTMLElement>(".wheel")!;
const items = [...anatomy.querySelectorAll<HTMLElement>(".layers li")];
const leaders = anatomy.querySelector<SVGElement>(".leaders")!;
const [angle, name] = [themes.querySelector<HTMLElement>("[data-angle]")!, themes.querySelector<HTMLElement>("[data-name]")!];

const COUNT = around.length;
const ease = (share: number) => (share < 0.5 ? 4 * share ** 3 : 1 - (2 - 2 * share) ** 3 / 2);
const wrap = (index: number) => ((index % COUNT) + COUNT) % COUNT;
const title = (id: string) => id[0].toUpperCase() + id.slice(1);

/** How far the page has gone through `section`, from its top at the view's top to its bottom at the view's bottom. */
const through = (section: HTMLElement) => {
  const { top, height } = section.getBoundingClientRect();
  return clamp(-top / (height - innerHeight));
};
/** The middle and width of `element` from the middle of the screen it is laid out on. */
function spot(element: HTMLElement) {
  const box = element.getBoundingClientRect();
  const still = element.closest(".still")!.getBoundingClientRect();
  return { x: box.left - still.left + (box.width - still.width) / 2, y: still.height / 2 - (box.top - still.top) - box.height / 2, width: box.width };
}

/** How far over the wheel's middle the beam may come from: from the top of the screen, or from under the words where they stand over the wheel. */
function clear({ x, y, width }: { x: number; y: number; width: number }) {
  const box = themes.querySelector(".words")!.getBoundingClientRect();
  const still = rim.closest(".still")!.getBoundingClientRect();
  const over = box.right - still.left - still.width / 2 > x - width * 0.2;
  return over ? still.height / 2 - (box.bottom - still.top) - y : Infinity;
}

/** The filter at the gate, counted on over full turns. */
const turned = new Spring(0, 150, 21);
let rested = 0;
let touched = false;
let dragged = 0;
let grabbed: number | null = null;
let worn = 0;
let change = () => {};

/** Brings filter `index` to the gate; from now on the wheel is the visitor's. */
function choose(index: number) {
  touched = true;
  turned.target = index;
}

/** Wears the theme at the gate once it is there. */
function wear(now: number) {
  const id = around[wrap(Math.round(turned.value))];
  if (id === theme || Math.abs(turned.value - Math.round(turned.value)) > 0.12 || (grabbed !== null && now - worn < WORN)) return;
  worn = now;
  change();
  setTheme(id);
}

onTheme((id) => {
  const index = around.indexOf(id);
  angle.textContent = String((index * 360) / COUNT);
  name.textContent = title(id);
  rim.ariaValueNow = String(index + 1);
  rim.ariaValueText = title(id);
});

rim.addEventListener("keydown", (event) => {
  const steps: Record<string, number> = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1 };
  if (!(event.key in steps)) return;
  event.preventDefault();
  choose(Math.round(turned.target) + steps[event.key]);
});

/** Where a point of the view is around the wheel: its angle in filters and its distance in radii. */
function polar(x: number, y: number) {
  const { left, top, width } = rim.getBoundingClientRect();
  const [across, up] = [x - left - width / 2, top + width / 2 - y];
  return { angle: (Math.atan2(across, up) / (Math.PI * 2)) * COUNT, far: Math.hypot(across, up) / (width / 2) };
}
grip({
  holds(x, y) {
    const { far } = polar(x, y);
    return Math.abs(themes.getBoundingClientRect().top) < innerHeight * 0.6 && far > INNER * 0.97 && far < 1.12;
  },
  start(x, y) {
    grabbed = polar(x, y).angle;
    dragged = 0;
  },
  move(x, y) {
    const { angle } = polar(x, y);
    const by = ((grabbed! - angle + COUNT * 1.5) % COUNT) - COUNT / 2;
    grabbed = angle;
    dragged += Math.abs(by);
    touched = true;
    turned.value = turned.target = turned.value + by;
    return by;
  },
  end(speed) {
    // A press that turns nothing asks for the filter pressed.
    choose(Math.round(turned.value + (dragged < 0.1 ? grabbed! : clamp(speed * ROLL, -FAR, FAR))));
    grabbed = null;
  },
});

/** Turns the wheel by itself while it is watched and nobody has, and back once it is passed. */
function idle(now: number, watched: boolean) {
  if (touched || calm) return;
  if (!watched) {
    rested = now;
    if (turned.target !== 0 && themes.getBoundingClientRect().bottom < 0) turned.target = Math.round(turned.target / COUNT) * COUNT;
  } else if (now - rested > STAY) {
    rested = now;
    turned.target += 1;
  }
}

/** Draws the lines from the layers' names to the layers. */
function lead(layers: Layers, camera: PerspectiveCamera, open: number, chosen: number) {
  const still = leaders.getBoundingClientRect();
  const at = new Vector3();
  leaders.innerHTML = items
    .map((item, i) => {
      const { right, top, height } = item.getBoundingClientRect();
      layers.corner(i, camera, at);
      const [x, y] = [((at.x + 1) / 2) * document.documentElement.clientWidth - still.left, ((1 - at.y) / 2) * innerHeight - still.top];
      const [fromX, fromY] = [right - still.left + 14, top - still.top + height / 2];
      const share = clamp(open * 2.4 - 1.2 - i * 0.12) * (chosen < 0 || chosen === i ? 1 : 0.25);
      return `<g opacity="${share.toFixed(3)}"><path d="M${fromX} ${fromY}H${mix(fromX, x, 0.45).toFixed(1)}L${x.toFixed(1)} ${y.toFixed(1)}"/><circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="3"/></g>`;
    })
    .join("");
}

items.slice(1).forEach((item, i) => item.style.setProperty("--hue", HUES[i]));

if (renderer) {
  const scene = new Scene();
  const part: Show = { place: bench.querySelector<HTMLElement>(".still")!, scene, panes: [], frame: () => {} };
  const [tiltX, tiltY, aim] = [new Spring(0, 60, 14), new Spring(0, 60, 14), new Spring(0, 70, 16)];
  addEventListener("pointermove", ({ clientX, clientY }) => ([tiltX.target, tiltY.target] = [(clientY / innerHeight) * 2 - 1, (clientX / innerWidth) * 2 - 1]));
  near(bench, () => {
    const pane = new Pane("card", copy.anatomy_title, "clear");
    part.panes.push(pane);
    const [layers, wheel] = [new Layers(pane), new Wheel(COUNT)];
    wheel.group.renderOrder = -1;
    scene.add(wheel.group, layers.group);
    let waiting = -1;
    change = () => {
      if (!drawable) return;
      pane.hold();
      [waiting, layers.wipe.value] = [pane.pictures, 0];
    };
    onTheme((id, side) => {
      layers.color(side === "dark");
      wheel.uniforms.dark.value = side === "dark" ? 1 : 0;
      wheel.dye(around.map((each) => colorOf(each, "primary")));
      layers.hue.value = wheel.uniforms.hue.value = rgb(colorOf(id, "primary"));
    });
    part.frame = (now, delta, box, camera) => {
      const p = through(anatomy);
      const open = calm ? Number(p > 0.04 && p < 0.88) : ease(clamp((p - 0.03) / 0.27)) * (1 - ease(clamp((p - 0.85) / 0.14)));
      const chosen = p < 0.34 || p > 0.84 ? -1 : Math.min(3, Math.floor((p - 0.34) / 0.125));
      const entered = ease(clamp(1.1 - themes.getBoundingClientRect().top / innerHeight));
      for (const spring of [tiltX, tiltY, aim, turned]) spring.step(delta);
      aim.target = chosen < 0 ? 0 : 1.5 - chosen;
      idle(now, entered > 0.98 && through(themes) < 1);
      wear(now);
      if (waiting >= 0 && pane.pictures > waiting) waiting = -1;
      if (waiting < 0) layers.wipe.value = Math.min(1, layers.wipe.value + delta / WIPE);

      const stage = pane.surface.shown && pane.surface.frame.contentDocument?.querySelector("[data-testid=stage]");
      if (stage) tall = stage.scrollHeight;
      layers.resize(WIDE, tall);

      const [apart, together] = [spot(slot), spot(rim)];
      const outer = together.width / 2;
      const inside = (outer * INNER * 2 * ROOM) / Math.hypot(WIDE, tall);
      const scale = mix(Math.min(1, apart.width / WIDE) * (1 + open * 0.06), inside, entered);
      const [x, y] = [mix(apart.x, together.x, entered), mix(apart.y, together.y, entered)];
      const lift = Math.sin(LEAN) * 118 * scale * open;
      layers.group.position.set(x, y - lift * (1.32 - aim.value * 0.35), 0);
      layers.group.scale.setScalar(scale);
      layers.group.rotation.set(-LEAN * open + tiltX.value * (open > 0.5 ? 0.05 : 0), 0, TURN * open + tiltY.value * 0.07 * open);
      layers.update(now, delta, open, chosen);
      pane.live = pane.surface.shown && grabbed === null;

      wheel.group.visible = entered > 0.02;
      wheel.group.position.set(together.x, together.y, 0);
      wheel.group.rotation.set(tiltX.value * 0.05, tiltY.value * 0.08, 0);
      wheel.resize(outer * INNER, outer, WIDE * inside, tall * inside, Math.min(box.height / 2 - together.y, clear(together)));
      wheel.uniforms.turn.value = turned.value;
      wheel.uniforms.open.value = clamp((entered - 0.3) / 0.7) * 2.2;
      wheel.uniforms.strength.value = clamp((entered - 0.6) / 0.4);
      wheel.uniforms.glow.value = wheel.uniforms.strength.value * 0.5;

      layers.group.updateMatrixWorld(true);
      items.forEach((item, i) => item.toggleAttribute("data-on", chosen < 0 || chosen === i));
      lead(layers, camera, open, chosen);
    };
  });
  show(part);
} else {
  near(bench, () => {
    new Surface(slot, "card", copy.anatomy_title, "clear");
    new Surface(rim, "card", copy.themes_a11y, "clear");
    items.forEach((item) => item.toggleAttribute("data-on", true));
    onTheme(() => rim.style.setProperty("--filters", `conic-gradient(from ${-180 / COUNT}deg, ${around.map((id, i) => `${colorOf(id, "primary")} ${(i * 360) / COUNT}deg ${((i + 0.88) * 360) / COUNT}deg, transparent 0 ${((i + 1) * 360) / COUNT}deg`).join()})`));
    onFrame((now, delta) => {
      turned.step(delta);
      wear(now);
      idle(now, Math.abs(themes.getBoundingClientRect().top) < innerHeight);
      rim.style.setProperty("--turn", String(turned.value));
    });
  });
}

// The bar's link lands where the wheel stands whole.
document.querySelector('a[href="#themes"]')!.addEventListener("click", (event) => {
  event.preventDefault();
  const top = themes.getBoundingClientRect().top + scrollY + innerHeight * 0.1;
  if (lenis) lenis.scrollTo(top, { duration: 1.6 });
  else scrollTo(0, top);
});
