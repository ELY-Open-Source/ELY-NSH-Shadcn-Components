import { Group, InstancedBufferAttribute, InstancedBufferGeometry, type Mesh, PlaneGeometry, Vector2 } from "three";
import { aura, pane, PLAIN, rgb } from "../space/glass.ts";

/** The part of a filter's share of the wheel that is glass. */
const GLASS = 0.86;

const VERTEX = `
attribute float index;
attribute vec3 tint;
uniform float turn, inner, outer, open, count;
varying vec2 vFrom, vSize;
varying vec3 vTint;
varying float vLit;
void main() {
  float share = 6.283185307 / count;
  float past = mod(index - turn + count * 0.5, count) - count * 0.5;
  vLit = smoothstep(1.0, 0.0, abs(past));
  // The filters come in one after another, around the wheel.
  float in_ = smoothstep(0.0, 0.3, open - abs(past) / count * 1.4);
  float radius = mix(inner, outer, position.y + 0.5) + vLit * (outer - inner) * 0.16 + (1.0 - in_) * outer * 0.35;
  float angle = (past + position.x * ${GLASS}) * share;
  vSize = vec2((inner + outer) * 0.5 * share * ${GLASS}, outer - inner);
  vFrom = position.xy * vSize;
  vTint = tint * in_;
  vLit *= in_;
  gl_Position = projectionMatrix * modelViewMatrix * vec4(sin(angle) * radius, cos(angle) * radius, vLit * 26.0 - (1.0 - in_) * 300.0, 1.0);
}`;
const FRAGMENT = `
uniform float dark, open;
varying vec2 vFrom, vSize;
varying vec3 vTint;
varying float vLit;
void main() {
  float radius = 9.0;
  vec2 past = abs(vFrom) - vSize * 0.5 + radius;
  float edge = radius - length(max(past, 0.0)) - min(max(past.x, past.y), 0.0);
  float pixel = fwidth(edge);
  float inside = smoothstep(0.0, pixel, edge);
  float rim = 1.0 - smoothstep(0.8, 0.8 + pixel, edge);
  float sheen = smoothstep(-0.5, 0.5, vFrom.y / vSize.y) * 0.3 + exp(-edge / 6.0) * 0.5;
  float there = inside * smoothstep(0.0, 0.2, open);
  float fill = mix(0.5, 0.97, vLit) + sheen * 0.5;
  vec3 glass = mix(vTint, vec3(1.0), rim * 0.4 + sheen * mix(0.22, 0.34, vLit));
  float cover = clamp(fill + rim * 0.4, 0.0, 1.0) * there;
  gl_FragColor = vec4(glass * cover, cover);
}`;

/** White light from above, through the filter at the top, onto what stands in the middle. */
const BEAM = `
uniform vec3 hue;
uniform vec2 large;
uniform float dark, strength, inner, outer, top;
varying vec2 from;
void main() {
  float gate = (inner + outer) * 0.5;
  float y = from.y;
  float out_ = clamp((gate - y) / gate, 0.0, 1.6);
  float wide = y > gate ? outer * 0.07 : mix(outer * 0.07, large.x * 0.7, smoothstep(0.0, 1.1, out_));
  // White light frays into its colors at the edges.
  vec3 across = exp(-pow(vec3(abs(from.x - wide * 0.07), abs(from.x), abs(from.x + wide * 0.07)) / wide, vec3(2.2)));
  float light = (y > gate ? 0.8 : 0.5 / (1.0 + out_ * 3.2)) * smoothstep(-gate * 0.5, gate * 0.3, y) * smoothstep(top, top - 40.0, y) * strength;
  vec3 color = across * (y > gate ? vec3(1.0) : hue) * light;
  if (OPEN && abs(from.x) < large.x * 0.5 && abs(y) < large.y * 0.5) color = vec3(0.0);
  float cover = max(color.r, max(color.g, color.b));
  gl_FragColor = mix(vec4((y > gate ? vec3(0.5) : hue) * cover * 0.28, cover * 0.28), vec4(color, 0.0), dark);
}`;

/** A wheel of color filters, one for each theme, around what they color. */
export class Wheel {
  readonly group = new Group();
  readonly uniforms = {
    turn: { value: 0 },
    inner: { value: 1 },
    outer: { value: 1 },
    open: { value: 0 },
    count: { value: 1 },
    dark: { value: 1 },
    hue: { value: rgb("#ffffff") },
    large: { value: new Vector2(1, 1) },
    strength: { value: 0 },
    glow: { value: 0 },
    top: { value: 1 },
  };
  private readonly filters = new InstancedBufferGeometry();
  private readonly beam: Mesh;
  private readonly around: Mesh;

  constructor(count: number) {
    const quad = new PlaneGeometry(1, 1, 12, 1);
    this.filters.setIndex(quad.index);
    this.filters.setAttribute("position", quad.getAttribute("position"));
    this.filters.setAttribute("index", new InstancedBufferAttribute(Float32Array.from({ length: count }, (_, i) => i), 1));
    this.filters.setAttribute("tint", new InstancedBufferAttribute(new Float32Array(count * 3), 3));
    this.filters.instanceCount = count;
    this.uniforms.count.value = count;
    this.beam = pane(new PlaneGeometry(1, 1), PLAIN, BEAM, this.uniforms);
    this.around = aura({ ...this.uniforms, strength: this.uniforms.glow });
    this.group.add(this.around, this.beam, pane(this.filters, VERTEX, FRAGMENT, this.uniforms));
  }

  /** Makes the wheel `outer` points from its middle to its rim, with room for something `width` by `height` in it and `above` points of page over its middle. */
  resize(inner: number, outer: number, width: number, height: number, above: number) {
    const { uniforms } = this;
    if (uniforms.outer.value === outer && uniforms.large.value.x === width && uniforms.top.value === above) return;
    uniforms.inner.value = inner;
    uniforms.outer.value = outer;
    uniforms.large.value.set(width, height);
    uniforms.top.value = above;
    this.beam.geometry.dispose();
    this.beam.geometry = new PlaneGeometry(outer * 2, above + outer).translate(0, (above - outer) / 2, 0);
    this.around.geometry.dispose();
    this.around.geometry = new PlaneGeometry(outer * 2.6, outer * 2.6);
  }

  /** Gives the filters their colors. */
  dye(tints: string[]) {
    const tint = this.filters.getAttribute("tint") as InstancedBufferAttribute;
    tint.set(tints.flatMap(rgb));
    tint.needsUpdate = true;
  }
}
