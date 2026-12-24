import { type Mesh, PlaneGeometry, Scene, type Texture, Vector2, Vector4 } from "three";
import { calm, clamp, mix, Spring } from "../clock.ts";
import copy from "../copy.json";
import { colors } from "../light/spectrum.json";
import { aura, pane as glass, PLAIN, rgb } from "../space/glass.ts";
import { Pane } from "../space/pane.ts";
import { drawable, renderer, show, type Show } from "../space/space.ts";
import { near, Surface } from "../surface.ts";
import { colorOf, onTheme } from "../theme.ts";

/** The points the app lays itself out in, on wide and on narrow screens, before it says how tall it is. */
const [WIDE, NARROW] = [1360, 408];
let tall = 640;
/** The part of the way at which the first piece leaves, how much later each next one does, and how long one is under way. */
const [LEAVE, LATER, UNDERWAY] = [0.04, 0.035, 0.42];
/** From where on all pieces are home and the app takes the pointer. */
const HOME = 0.84;

const section = document.querySelector<HTMLElement>("#dashboard")!;
const still = section.querySelector<HTMLElement>(".still")!;
const slot = section.querySelector<HTMLElement>(".slot")!;

const TILE = `
uniform sampler2D picture;
uniform vec2 page;
uniform vec4 box;
uniform vec3 hue;
uniform float away, dark, strength;
varying vec2 from;
void main() {
  vec2 past = abs(from) - box.zw * 0.5 + 12.0;
  float edge = length(max(past, 0.0)) + min(max(past.x, past.y), 0.0) - 12.0;
  float pixel = fwidth(edge);
  float inside = 1.0 - smoothstep(-pixel, pixel, edge);
  vec2 at = (box.xy + vec2(from.x + box.z * 0.5, box.w * 0.5 - from.y)) / page;
  vec4 light = texture2D(picture, at, -0.5) * inside;
  // Under way a piece is a pane of glass: its rim carries the light it is made of.
  float rim = exp(edge / 5.0) * inside * away;
  float body = inside * away * (0.05 + 0.1 * smoothstep(-0.5, 0.5, from.y / box.w));
  light = light * (1.0 - body) + mix(vec4(hue * hue * 0.8, 1.0) * (rim * 0.75 + body), vec4(hue * (rim * 0.9 + body), body), dark);
  gl_FragColor = light * strength;
}`;

/** A piece of the dashboard: where it belongs on the page and where it comes from. */
class Tile {
  readonly mesh: Mesh;
  readonly uniforms;
  private readonly spin: [number, number, number];

  constructor(
    readonly element: HTMLElement,
    private readonly index: number,
    private readonly count: number,
    shared: { picture: { value: Texture }; page: { value: Vector2 }; dark: { value: number }; strength: { value: number } },
  ) {
    const hue = { value: rgb(colors[Math.round(((index + 0.5) / count) * 300) + 20]) };
    this.uniforms = { ...shared, box: { value: new Vector4() }, hue, away: { value: 1 } };
    this.mesh = glass(new PlaneGeometry(1, 1), PLAIN, TILE, this.uniforms);
    const turn = index * 2.4;
    this.spin = [Math.sin(turn) * 1.1, Math.cos(turn * 1.3) * 1.3, Math.sin(turn * 0.7) * 0.7];
  }

  /** Reads its place on the page. */
  measure() {
    const { left, top, width, height } = this.element.getBoundingClientRect();
    const { value: box } = this.uniforms.box;
    if (box.x === left && box.y === top && box.z === width && box.w === height) return;
    if (box.z !== width || box.w !== height) {
      this.mesh.geometry.dispose();
      this.mesh.geometry = new PlaneGeometry(width, height);
    }
    box.set(left, top, width, height);
  }

  /** Stands it `through` of its way home, on a page of `wide` by `high` points in a view `reach` across. */
  place(through: number, now: number, wide: number, high: number, reach: [number, number]) {
    const { x, y, z, w } = this.uniforms.box.value;
    const raw = clamp((through - LEAVE - this.index * LATER) / UNDERWAY);
    const home = raw < 0.5 ? 4 * raw ** 3 : 1 - (2 - 2 * raw) ** 3 / 2;
    const far = 1 - home;
    // They circle the words and spiral in.
    const angle = (this.index / this.count) * Math.PI * 2 + now * 0.00006 + home * 1.7;
    this.mesh.position.set(
      mix(Math.cos(angle) * reach[0] * 0.44, x + z / 2 - wide / 2, home),
      mix(Math.sin(angle) * reach[1] * 0.42, high / 2 - y - w / 2, home),
      far * (Math.sin(angle * 2) * 380 - 260) + Math.sin(home * Math.PI) * 240,
    );
    const drift = calm ? 0 : Math.sin(now * 0.0005 + this.index) * 0.12;
    this.mesh.rotation.set((this.spin[0] + drift) * far, (this.spin[1] + drift) * far, this.spin[2] * far);
    this.mesh.scale.setScalar(mix(0.62, 1, home));
    this.uniforms.away.value = far;
  }
}

if (renderer) {
  const scene = new Scene();
  const part: Show = { place: still, scene, panes: [], frame: () => {} };
  const [tiltX, tiltY] = [new Spring(0, 60, 14), new Spring(0, 60, 14)];
  addEventListener("pointermove", ({ clientX, clientY }) => ([tiltX.target, tiltY.target] = [(clientY / innerHeight) * 2 - 1, (clientX / innerWidth) * 2 - 1]));
  near(section, () => {
    const pane = new Pane("dashboard", copy.dashboard_title, "clear");
    part.panes.push(pane);
    const shared = { picture: { value: pane.picture as Texture }, page: { value: new Vector2(1, 1) }, dark: { value: 0 }, strength: { value: 1 } };
    const glow = { hue: { value: rgb("#ffffff") }, large: { value: new Vector2(1, 1) }, dark: shared.dark, strength: { value: 0 } };
    const halo = aura(glow);
    halo.renderOrder = -1;
    scene.add(halo, pane.stand);
    let tiles: Tile[] = [];
    onTheme((id, side) => {
      shared.dark.value = side === "dark" ? 1 : 0;
      glow.hue.value = rgb(colorOf(id, "primary"));
    });
    part.frame = (_, delta, box) => {
      const { top, height } = section.getBoundingClientRect();
      const through = calm ? 1 : clamp(-top / (height - innerHeight) + 0.02);
      section.style.setProperty("--risen", String(clamp(through / 0.5)));
      for (const spring of [tiltX, tiltY]) spring.step(delta);

      const wide = box.width > 900 ? WIDE : NARROW;
      const stage = pane.surface.shown && pane.surface.frame.contentDocument?.querySelector("[data-testid=stage]");
      if (stage) tall = stage.scrollHeight;
      pane.resize(wide, tall);
      [pane.width, pane.height] = [wide, tall];
      shared.page.value.set(wide, tall);
      if (stage && tiles.length === 0) {
        const pieces = [...stage.querySelectorAll<HTMLElement>("[data-testid^=tile-]")];
        tiles = pieces.map((element, index) => new Tile(element, index, pieces.length, shared));
        for (const { mesh } of tiles) scene.add(mesh);
      }

      const place = slot.getBoundingClientRect();
      const scale = Math.min(place.width / wide, place.height / tall, 1);
      const [x, y] = [place.left + place.width / 2 - box.left - box.width / 2, box.height / 2 - (place.top - box.top) - place.height / 2];
      const home = through >= HOME;
      scene.position.set(x, y, 0);
      scene.scale.setScalar(scale);
      scene.rotation.set(tiltX.value * 0.025, tiltY.value * 0.04, 0);
      for (const tile of tiles) {
        tile.measure();
        tile.mesh.visible = tile.uniforms.box.value.z > 0 && (drawable || !home);
        tile.place(through, performance.now(), wide, tall, [box.width / scale, box.height / scale]);
      }
      halo.scale.set(wide * 1.8, tall * 1.8, 1);
      glow.large.value.set(wide / (wide * 1.8), tall / (tall * 1.8));
      glow.strength.value = clamp((through - 0.6) / 0.24) * (shared.dark.value ? 0.4 : 0.16);
      pane.live = home && pane.surface.shown;
    };
  });
  show(part);
} else {
  near(section, () => new Surface(slot, "dashboard", copy.dashboard_title, "clear"));
}
