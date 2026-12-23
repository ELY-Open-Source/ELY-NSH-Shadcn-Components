import { BoxGeometry, Group, type Mesh, type PerspectiveCamera, PlaneGeometry, type Texture, Vector2, Vector3 } from "three";
import { clamp, Spring } from "../clock.ts";
import { colors } from "../light/spectrum.json";
import { pane as glass, PLAIN, rgb } from "../space/glass.ts";
import type { Pane } from "../space/pane.ts";
import { LINE, type Mark, Sheet } from "../space/sheet.ts";

/** The colors of the layers above the picture: a wavelength each. */
export const HUES = [colors[100], colors[152], colors[214]];
/** How far apart the layers stand, and how much higher a box is than the one around it, in points. */
const APART = 118;
const STEP = 5;
/** The least a finger gets of a control, both ways. */
const LEAST = 44;
/** How long the tour stays on a control while nobody points at one, in milliseconds. */
const STAY = 1500;

const PICTURE = `
uniform sampler2D picture, past;
uniform vec2 size;
uniform vec3 hue;
uniform float strength, wipe, dark;
varying vec2 from;
void main() {
  vec2 at = vec2(from.x / size.x + 0.5, 0.5 - from.y / size.y);
  vec4 page = texture2D(picture, at, -0.5);
  if (wipe < 1.0) {
    // New colors come down over the old ones behind a line of their light.
    float edge = wipe * 1.2 - 0.1;
    page = mix(texture2D(past, at, -0.5), page, smoothstep(edge + 0.05, edge - 0.05, at.y));
    page.rgb = mix(page.rgb, hue * page.a, exp(-pow((at.y - edge) / 0.03, 2.0)) * step(0.001, wipe) * 0.85);
  }
  gl_FragColor = page * strength;
}`;

const COLUMN_VERTEX = `
varying vec3 at;
varying float side;
void main() {
  at = position;
  side = 1.0 - abs(normal.z);
  gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
}`;
const COLUMN = `
uniform vec3 hues[3];
uniform float dark, strength;
varying vec3 at;
varying float side;
void main() {
  float corner = smoothstep(0.42, 0.5, min(abs(at.x), abs(at.y)));
  float light = side * (0.09 + 0.5 * corner) * strength;
  // It takes on the color of each layer it passes.
  float level = at.z * 3.0;
  vec3 hue = mix(mix(mix(vec3(1.0), hues[0], clamp(level, 0.0, 1.0)), hues[1], clamp(level - 1.0, 0.0, 1.0)), hues[2], clamp(level - 2.0, 0.0, 1.0));
  gl_FragColor = mix(vec4(hue * light * 0.6, light), vec4(hue * light, 0.0), dark);
}`;

/** A part of the app as its page has it: where it is, how deep, and what screen readers get of it. */
interface Part {
  element: Element;
  left: number;
  top: number;
  width: number;
  height: number;
  radius: number;
  depth: number;
  role: string | null;
  words: string;
}

const STATES = ["checked", "expanded", "valuenow", "selected", "disabled"];
const ROLES = "[role], input";

/** What screen readers get of `element`, in the words of its attributes. */
function semantics(element: Element) {
  const role = element.getAttribute("role") ?? "textbox";
  const states = STATES.flatMap((state) => {
    const value = element.getAttribute(`aria-${state}`);
    if (value === null || (state === "disabled" && value === "false")) return [];
    return state === "disabled" ? "disabled" : `${state}=${value}`;
  });
  return { role, words: [role, `"${element.getAttribute("aria-label") ?? ""}"`, ...states].join(" ") };
}

/** Every view of `stage`, outermost first; one that only repeats the box around it counts as that one. */
function read(stage: Element): Part[] {
  const parts: Part[] = [];
  const visit = (around: Element, depth: number, last: DOMRect) => {
    for (const element of around.children) {
      const box = element.getBoundingClientRect();
      const named = element.matches(ROLES);
      const same = Math.abs(box.left - last.left) + Math.abs(box.top - last.top) + Math.abs(box.width - last.width) + Math.abs(box.height - last.height) < 1;
      const counts = element.matches(".nsh-v, input") && box.width > 3 && box.height > 3 && (!same || named);
      if (counts) parts.push({ element, left: box.left, top: box.top, width: box.width, height: box.height, depth, radius: parseFloat(getComputedStyle(element).borderTopLeftRadius) || 0, ...(named ? semantics(element) : { role: null, words: "" }) });
      visit(element, counts && !same ? depth + 1 : depth, counts ? box : last);
    }
  };
  visit(stage, 0, stage.getBoundingClientRect());
  return parts;
}

/** A live app taken apart: its picture, the boxes it lays out, what it says to screen readers, and what a finger can press, one above the other. */
export class Layers {
  readonly group = new Group();
  readonly picture: Mesh;
  /** The colors of the theme coming in are over the ones before by this much. */
  readonly wipe = { value: 1 };
  readonly hue = { value: rgb("#ffffff") };
  private readonly dark = { value: 1 };
  private readonly size = { value: new Vector2(1, 1) };
  private readonly fade = { value: 1 };
  private readonly sheets = HUES.map(() => new Sheet(90));
  private readonly levels = [0, 1, 2, 3].map(() => new Group());
  private readonly strengths = [new Spring(1, 90, 18), new Spring(0, 90, 18), new Spring(0, 90, 18), new Spring(0, 90, 18)];
  private readonly column: Mesh;
  private readonly lit = { value: 0 };
  private pointed: Element | null = null;
  private watched: Document | null = null;

  constructor(private readonly live: Pane) {
    this.picture = glass(new PlaneGeometry(1, 1), PLAIN, PICTURE, { picture: { value: live.picture as Texture }, past: { value: live.past as Texture }, size: this.size, strength: this.fade, wipe: this.wipe, hue: this.hue, dark: this.dark });
    this.column = glass(new BoxGeometry(1, 1, 1).translate(0, 0, 0.5), COLUMN_VERTEX, COLUMN, { hues: { value: HUES.map((hue) => new Vector3(...rgb(hue))) }, dark: this.dark, strength: this.lit });
    this.levels[0].add(this.picture, live.stand);
    this.sheets.forEach((sheet, i) => {
      sheet.uniforms.hue.value = rgb(HUES[i]);
      this.levels[i + 1].add(sheet.mesh);
    });
    this.group.add(...this.levels, this.column);
    this.group.traverse((object) => (object.renderOrder = this.levels.findIndex((level) => level.children.includes(object)) + 1 || 5));
  }

  color(dark: boolean) {
    this.dark.value = dark ? 1 : 0;
    for (const { uniforms } of this.sheets) uniforms.dark.value = this.dark.value;
  }

  /** Makes the app's page `width` by `height` points. */
  resize(width: number, height: number) {
    if (this.size.value.x === width && this.size.value.y === height) return;
    this.size.value.set(width, height);
    this.live.resize(width, height);
    [this.live.width, this.live.height] = [width, height];
    this.picture.geometry.dispose();
    this.picture.geometry = new PlaneGeometry(width, height);
    for (const { uniforms } of this.sheets) uniforms.size.value = { x: width, y: height };
  }

  /** Stands the layers `open` apart, each a little after the one below, and lights layer `chosen`, or all alike when it is none. */
  update(now: number, delta: number, open: number, chosen: number) {
    this.levels.forEach((level, i) => {
      level.position.z = APART * i * clamp(open * 1.45 - i * 0.15);
      const strength = this.strengths[i];
      const rest = i === 0 ? 1 : clamp(open * 2.2 - i * 0.2);
      strength.target = chosen < 0 || chosen === i ? rest : rest * (i === 0 ? 0.5 : 0.3);
      strength.step(delta);
      level.visible = strength.value > 0.004;
      if (i > 0) this.sheets[i - 1].uniforms.strength.value = strength.value;
    });
    this.fade.value = this.strengths[0].value;
    this.column.visible = open > 0.01;
    if (open < 0.01) return;
    const stage = this.stage();
    if (!stage) return;
    const parts = read(stage);
    const controls = parts.filter(({ role }) => role !== null && role !== "heading");
    const picked = controls.find(({ element }) => element === this.pointed) ?? controls[Math.floor(now / STAY) % controls.length];
    this.sheets[0].draw(this.boxes(parts, picked));
    this.sheets[1].draw(this.names(parts, picked));
    this.sheets[2].draw(this.targets(controls, picked));
    this.stretch(picked, open);
  }

  /** Where the outermost corner of layer `i` is in the view. */
  corner(i: number, camera: PerspectiveCamera, into: Vector3) {
    return this.levels[i].localToWorld(into.set(-this.size.value.x / 2, this.size.value.y / 2, 0)).project(camera);
  }

  /** The app's page, listened to for what is pointed at. */
  private stage() {
    const page = this.live.surface.shown ? this.live.surface.frame.contentDocument : null;
    if (page && page !== this.watched) {
      this.watched = page;
      const point = ({ target }: Event) => (this.pointed = (target as Element).closest?.(ROLES) ?? null);
      page.addEventListener("pointermove", point);
      page.addEventListener("pointerdown", point);
      page.addEventListener("focusin", point);
      page.documentElement.addEventListener("pointerleave", () => (this.pointed = null));
    }
    return page?.querySelector("[data-testid=stage]") ?? null;
  }

  private boxes(parts: Part[], picked?: Part): Mark[] {
    // What holds other boxes is only hinted at.
    const around = new Set<Element | null>(parts.map(({ element }) => element.parentElement));
    const marks = parts.map(({ element, left, top, width, height, radius, depth }) => {
      const lit = picked && (element === picked.element || picked.element.contains(element));
      return { left, top, width, height, radius, lift: depth * STEP, line: lit ? 1 : around.has(element) ? 0.16 : 0.62, fill: lit ? 0.16 : 0.012 };
    });
    return picked ? [...marks, this.words(picked, `${Math.round(picked.width)} × ${Math.round(picked.height)}`, picked.depth * STEP)] : marks;
  }

  private names(parts: Part[], picked?: Part): Mark[] {
    const written: (Mark & { long: number })[] = [];
    const boxes = parts.flatMap((part) => {
      if (part.role === null) return [];
      const lit = part === picked;
      const words = { ...this.words(part, part.words, 0), line: lit ? 1 : 0.75, long: this.sheets[0].measure(part.words) };
      // Words that would run into others go under their box.
      if (written.some((other) => Math.abs(other.top - words.top) < LINE[1] && other.left < words.left + words.long + 6 && words.left < other.left + other.long + 6)) words.top = part.top + part.height + 3;
      written.push(words);
      return { left: part.left - 2, top: part.top - 2, width: part.width + 4, height: part.height + 4, radius: part.radius + 2, line: lit ? 1 : 0.45, fill: lit ? 0.2 : 0.05 };
    });
    return [...boxes, ...written];
  }

  private targets(controls: Part[], picked?: Part): Mark[] {
    const marks = controls.map((part) => {
      const [width, height] = [Math.max(LEAST, part.width), Math.max(LEAST, part.height)];
      const lit = part === picked;
      return { left: part.left + (part.width - width) / 2, top: part.top + (part.height - height) / 2, width, height, radius: 10, line: lit ? 1 : 0.6, fill: lit ? 0.34 : 0.1 };
    });
    const i = controls.indexOf(picked!);
    return picked ? [...marks, this.words(marks[i], `${Math.round(marks[i].width)} × ${Math.round(marks[i].height)}`, 0)] : marks;
  }

  /** A line of words over `box`, from its left end, or up to its right one where the page ends. */
  private words(box: { left: number; top: number; width: number }, words: string, lift: number): Mark {
    const long = this.sheets[0].measure(words);
    const left = box.left + long > this.size.value.x - 20 ? box.left + box.width - long : box.left;
    return { left, top: box.top - LINE[1] - 3, width: LINE[0], height: LINE[1], lift, line: 1, words };
  }

  /** Stretches the column of light through all layers over `part`. */
  private stretch(part: Part | undefined, open: number) {
    this.lit.value = part ? clamp(open * 3 - 2) * Math.max(...this.strengths.slice(1).map(({ value }) => value)) : 0;
    if (!part) return;
    const { x, y } = this.size.value;
    this.column.position.set(part.left + part.width / 2 - x / 2, y / 2 - part.top - part.height / 2, 0);
    this.column.scale.set(part.width, part.height, Math.max(1, this.levels[3].position.z));
  }
}
