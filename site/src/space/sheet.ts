import { CanvasTexture, InstancedBufferAttribute, InstancedBufferGeometry, type Mesh, PlaneGeometry, type Texture } from "three";
import { pane } from "./glass.ts";

/** A box on a sheet, in points from the sheet's top left, `lift` above it; with `words`, a line of them instead. */
export interface Mark {
  left: number;
  top: number;
  width: number;
  height: number;
  radius?: number;
  lift?: number;
  /** How strong its outline and its inside are. */
  line?: number;
  fill?: number;
  words?: string;
}

/** The points and the pixels a point has of a line of words. */
export const LINE = [270, 16];
const FINE = 3;
const ROWS = 24;
const FACE = '500 10.5px "Geist Mono"';

const VERTEX = `
attribute vec4 box, look;
attribute float row;
uniform vec2 size;
varying vec2 vFrom, vSize;
varying vec4 vLook;
varying float vRow;
void main() {
  float around = row < 0.0 ? 3.0 : 0.0;
  vSize = box.zw;
  vFrom = position.xy * (box.zw + 2.0 * around);
  vLook = look;
  vRow = row;
  vec2 middle = vec2(box.x + box.z * 0.5 - size.x * 0.5, size.y * 0.5 - box.y - box.w * 0.5);
  gl_Position = projectionMatrix * modelViewMatrix * vec4(middle + vFrom, look.y, 1.0);
}`;

const FRAGMENT = `
uniform sampler2D lines;
uniform vec3 hue;
uniform float dark, strength;
varying vec2 vFrom, vSize;
varying vec4 vLook;
varying float vRow;
void main() {
  float light;
  if (vRow >= 0.0) {
    vec2 at = vFrom / vSize + 0.5;
    light = texture2D(lines, vec2(at.x, (vRow + 1.0 - at.y) / ${ROWS}.0), -0.6).a * vLook.z;
  } else {
    vec2 past = abs(vFrom) - vSize * 0.5 + vLook.x;
    float edge = length(max(past, 0.0)) + min(max(past.x, past.y), 0.0) - vLook.x;
    float pixel = fwidth(edge);
    float line = 1.0 - smoothstep(0.55, 0.55 + pixel, abs(edge));
    light = line * vLook.z + (1.0 - smoothstep(-pixel, pixel, edge)) * vLook.w;
  }
  light *= strength;
  gl_FragColor = mix(vec4(hue * hue * 0.7 * light, light), vec4(mix(hue, vec3(1.0), 0.25) * light, light * 0.25), dark);
}`;

/** Boxes and words drawn on a plane, as sharp on a slant as on the page. */
export class Sheet {
  readonly mesh: Mesh;
  readonly uniforms = { size: { value: { x: 1, y: 1 } }, lines: { value: null as Texture | null }, hue: { value: [1, 1, 1] }, dark: { value: 1 }, strength: { value: 1 } };
  private readonly geometry = new InstancedBufferGeometry();
  private readonly paper = document.createElement("canvas");
  private readonly pen = this.paper.getContext("2d")!;
  private readonly lines = new CanvasTexture(this.paper);
  private written = "";

  constructor(private readonly most: number) {
    [this.paper.width, this.paper.height] = [LINE[0] * FINE, LINE[1] * FINE * ROWS];
    const quad = new PlaneGeometry(1, 1);
    this.geometry.setIndex(quad.index);
    this.geometry.setAttribute("position", quad.getAttribute("position"));
    for (const [name, parts] of [["box", 4], ["look", 4], ["row", 1]] as const) this.geometry.setAttribute(name, new InstancedBufferAttribute(new Float32Array(most * parts), parts));
    this.lines.flipY = false;
    this.uniforms.lines.value = this.lines;
    this.mesh = pane(this.geometry, VERTEX, FRAGMENT, this.uniforms);
  }

  /** The points `words` take. */
  measure(words: string) {
    this.pen.font = FACE;
    return this.pen.measureText(words).width;
  }

  /** Draws `marks` in place of the ones before. */
  draw(marks: Mark[]) {
    const { box, look, row } = this.geometry.attributes as Record<"box" | "look" | "row", InstancedBufferAttribute>;
    const lines: string[] = [];
    marks.slice(0, this.most).forEach(({ left, top, width, height, radius = 0, lift = 0, line = 0, fill = 0, words }, i) => {
      box.setXYZW(i, left, top, width, height);
      look.setXYZW(i, radius, lift, line, fill);
      row.setX(i, words === undefined ? -1 : lines.push(words) - 1);
    });
    for (const attribute of [box, look, row]) attribute.needsUpdate = true;
    this.geometry.instanceCount = Math.min(marks.length, this.most);
    if (lines.join("\n") !== this.written) this.write(lines);
  }

  private write(lines: string[]) {
    const { pen } = this;
    this.written = lines.join("\n");
    pen.setTransform(FINE, 0, 0, FINE, 0, 0);
    pen.clearRect(0, 0, LINE[0], LINE[1] * ROWS);
    pen.font = FACE;
    pen.fillStyle = "#fff";
    pen.textBaseline = "middle";
    lines.slice(0, ROWS).forEach((words, i) => pen.fillText(words, 0, (i + 0.54) * LINE[1]));
    this.lines.needsUpdate = true;
  }
}
