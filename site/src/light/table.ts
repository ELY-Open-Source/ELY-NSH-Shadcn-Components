import type { Answer, Order } from "./worker.ts";
import Tracer from "./worker.ts?worker";

const SEGMENT = 12;
const NANOMETERS = 360;
/** The rays of one batch, and the most batches drawn in a frame. */
const RAYS = 3000;
const BATCHES = 12;
/** The share of the light so far that a frame keeps while the scene moves, and the most it keeps once it is still. */
const MOVING = 0.72;
const STILL = 0.985;
/** How many times the halo is halved, and how much of each size it takes. */
const HALVINGS = 6;
const HALO = 0.5;
/** How far from a quiet place the light is back to its strength, in points. */
const FEATHER = 170;
const QUIETS = 8;
/** The frames light gathers for once nothing changes any more: by then each looks like the last, and everything rests. */
const GATHER = 240;
/** Where frames are slow, as without a graphics card, it rests after so many milliseconds, once there were a few. */
const LONGEST = 10_000;
const FEW = 8;

const same = (a: Float32Array, b: Float32Array) => a.length === b.length && a.every((number, i) => number === b[i]);

const SCREEN = `#version 300 es
out vec2 at;
void main() {
  at = vec2(gl_VertexID == 1 ? 2.0 : 0.0, gl_VertexID == 2 ? 2.0 : 0.0);
  gl_Position = vec4(at * 2.0 - 1.0, 0.0, 1.0);
}`;

const RAY = `#version 300 es
layout(location = 0) in vec4 ends;
layout(location = 1) in uvec2 kind;
uniform highp sampler2D palette;
uniform vec2 middle;
uniform float strength;
flat out vec3 light;
void main() {
  vec4 way = ends / 16384.0;
  gl_Position = vec4(gl_VertexID == 0 ? way.xy : way.zw, 0.0, 1.0);
  vec2 run = abs((way.zw - way.xy) * middle);
  // A line lights one pixel per step of its longer side: slanted ones need more to be as bright.
  light = texelFetch(palette, ivec2(int(kind.x), 0), 0).rgb * strength * length(run) / max(max(run.x, run.y), 1e-4);
}`;

const LIT = `#version 300 es
precision highp float;
flat in vec3 light;
out vec4 color;
void main() { color = vec4(light, 1.0); }`;

const KEEP = `#version 300 es
precision highp float;
in vec2 at;
uniform sampler2D before;
uniform sampler2D fresh;
uniform vec2 moved;
uniform float share;
out vec4 color;
void main() {
  vec2 from = at + moved;
  bool shown = all(greaterThanEqual(from, vec2(0.0))) && all(lessThanEqual(from, vec2(1.0)));
  vec3 now = texture(fresh, at).rgb;
  color = vec4(shown ? mix(texture(before, from).rgb, now, share) : now, 1.0);
}`;

/** Halves a sheet, each point the mean of the sixteen around it. */
const HALVE = `#version 300 es
precision highp float;
in vec2 at;
uniform sampler2D light;
uniform vec2 step;
out vec4 color;
void main() {
  color = (texture(light, at + step * vec2(-1.0, -1.0)) + texture(light, at + step * vec2(1.0, -1.0)) + texture(light, at + step * vec2(-1.0, 1.0)) + texture(light, at + step * vec2(1.0, 1.0))) / 4.0;
}`;

/** Doubles a sheet through a tent, so that no edge of its pixels shows. */
const DOUBLE = `#version 300 es
precision highp float;
in vec2 at;
uniform sampler2D light;
uniform vec2 step;
uniform float strength;
out vec4 color;
void main() {
  vec3 sum = texture(light, at).rgb * 4.0;
  for (int i = 0; i < 4; i++) {
    vec2 side = vec2(i == 0 ? 1.0 : i == 1 ? -1.0 : 0.0, i == 2 ? 1.0 : i == 3 ? -1.0 : 0.0);
    vec2 corner = vec2(i < 2 ? 1.0 : -1.0, i % 2 == 0 ? 1.0 : -1.0);
    sum += texture(light, at + step * side).rgb * 2.0 + texture(light, at + step * corner).rgb;
  }
  color = vec4(sum / 16.0 * strength, 1.0);
}`;

const SHOW = `#version 300 es
precision highp float;
const float HUSH = 0.1;
in vec2 at;
uniform sampler2D light;
uniform sampler2D halo;
uniform vec3 paper;
uniform float dark;
uniform vec2 moved;
uniform vec4 quiet[8];
uniform int quiets;
uniform float feather;
out vec4 color;
vec3 encode(vec3 linear) { return mix(linear * 12.92, 1.055 * pow(linear, vec3(1.0 / 2.4)) - 0.055, step(0.0031308, linear)); }
float grain(vec2 p) { return fract(52.9829189 * fract(dot(p, vec2(0.06711056, 0.00583715)))) - 0.5; }
void main() {
  vec2 from = at + moved;
  bool shown = all(greaterThanEqual(from, vec2(0.0))) && all(lessThanEqual(from, vec2(1.0)));
  vec3 all = shown ? texture(light, from).rgb + texture(halo, from).rgb * dark : vec3(0.0);
  float hush = 1.0;
  for (int i = 0; i < quiets; i++) {
    vec2 past = max(abs(gl_FragCoord.xy - quiet[i].xy) - quiet[i].zw, 0.0);
    hush *= mix(HUSH, 1.0, smoothstep(0.0, 1.0, length(past) / feather));
  }
  all *= mix(1.0, hush, dark);
  float most = max(max(all.r, all.g), max(all.b, 1e-5));
  vec3 hue = all / most;
  // On dark paper light adds up and pales only where it is very strong; on white paper it can only tint, by its hue, as much as there is of it.
  vec3 strong = mix(hue, vec3(1.0), 0.85 * most / (most + 9.0));
  vec3 added = paper + (1.0 - paper) * strong * (1.0 - exp(-most));
  vec3 tinted = paper * mix(vec3(1.0), hue, (1.0 - exp(-most * 5.0)) * hush);
  color = vec4(encode(clamp(mix(tinted, added, dark), 0.0, 1.0)) + grain(gl_FragCoord.xy) / 255.0, 1.0);
}`;

/** A texture light is drawn on, with its framebuffer. */
interface Sheet {
  texture: WebGLTexture;
  target: WebGLFramebuffer;
  size: [number, number];
}

/** The light of the page: tracers follow it through the scene, and a canvas gathers what they find. */
export class LightTable {
  readonly gl: WebGL2RenderingContext;
  private readonly workers: Worker[] = [];
  private readonly ready: { worker: Worker; buffer: ArrayBuffer; count: number; rays: number }[] = [];
  private readonly rays: WebGLProgram;
  private readonly keep: WebGLProgram;
  private readonly show: WebGLProgram;
  private readonly halve: WebGLProgram;
  private readonly double: WebGLProgram;
  private readonly lines: { array: WebGLVertexArrayObject; buffer: WebGLBuffer }[] = [];
  private readonly empty: WebGLVertexArrayObject;
  private readonly palette: WebGLTexture;
  private sheets: { fresh: Sheet; now: Sheet; before: Sheet; halo: Sheet[] } | null = null;
  private still = 0;
  private moved: [number, number] = [0, 0];
  private size: [number, number] = [1, 1];
  private paper: [number, number, number] = [0, 0, 0];
  private dark = 1;
  private power = 1;
  private seen = { x: 0, y: 0, width: 1, height: 1 };
  private ratio = 1;
  private quiet = new Float32Array(QUIETS * 4);
  private quiets = 0;
  private readonly sent: Record<"shapes" | "beams", Float32Array> = { shapes: new Float32Array(), beams: new Float32Array() };
  private unchanged = 0;
  private changed = 0;
  private shown = true;
  private working = true;

  /** Draws on `canvas`; `started` hears of a tracer that is ready, `failed` of one that stopped. */
  constructor(private readonly canvas: HTMLCanvasElement, started: () => void, failed: () => void) {
    const gl = canvas.getContext("webgl2", { alpha: false, antialias: false, depth: false, stencil: false, powerPreference: "high-performance" });
    if (!gl || !gl.getExtension("EXT_color_buffer_float")) throw new Error("no floating point canvas");
    this.gl = gl;
    this.rays = this.program(RAY, LIT);
    this.keep = this.program(SCREEN, KEEP);
    this.show = this.program(SCREEN, SHOW);
    this.halve = this.program(SCREEN, HALVE);
    this.double = this.program(SCREEN, DOUBLE);
    this.empty = gl.createVertexArray();
    this.palette = gl.createTexture();
    const count = Math.min(4, Math.max(1, Math.floor((navigator.hardwareConcurrency || 4) / 2)));
    for (let i = 0; i < count; i++) {
      const worker = new Tracer();
      worker.onmessage = ({ data }: MessageEvent<Answer>) => {
        if (data.kind === "segments") return void this.ready.push({ worker, ...data });
        this.dye(data.palette);
        started();
      };
      worker.onerror = failed;
      this.workers.push(worker);
      this.tell(worker, { kind: "start", seed: i + 1, rays: RAYS });
    }
  }

  /** Makes the light table `width` by `height` points at `ratio` pixels a point. */
  resize(width: number, height: number, ratio: number) {
    const size: [number, number] = [Math.round(width * ratio), Math.round(height * ratio)];
    // Zoomed, the page has other points on as many pixels.
    this.ratio = ratio;
    if (this.sheets && size[0] === this.size[0] && size[1] === this.size[1]) return;
    this.size = size;
    [this.canvas.width, this.canvas.height] = size;
    if (this.sheets) for (const { texture, target } of Object.values(this.sheets).flat()) (this.gl.deleteTexture(texture), this.gl.deleteFramebuffer(target));
    const halo = Array.from({ length: HALVINGS }, (_, i) => this.sheet([Math.max(1, size[0] >> (i + 1)), Math.max(1, size[1] >> (i + 1))]));
    this.sheets = { fresh: this.sheet(size), now: this.sheet(size), before: this.sheet(size), halo };
    this.stir();
  }

  /** The paper the light falls on, in linear sRGB. */
  color(paper: [number, number, number], dark: boolean) {
    this.paper = paper;
    this.dark = dark ? 1 : 0;
    this.wake();
  }

  /** Dims the light behind `places`, where there is something to read; in points of the view. */
  hush(places: { left: number; top: number; width: number; height: number }[]) {
    const quiet = new Float32Array(QUIETS * 4);
    places.slice(0, QUIETS).forEach(({ left, top, width, height }, i) => {
      const middle = [left + width / 2, this.size[1] / this.ratio - top - height / 2, width / 2, height / 2];
      quiet.set(middle.map((number) => number * this.ratio), i * 4);
    });
    if (same(quiet, this.quiet)) return;
    [this.quiet, this.quiets] = [quiet, Math.min(places.length, QUIETS)];
    this.wake();
  }

  /** Puts shapes in the light, in points of the page. */
  shapes(numbers: Float32Array) {
    this.put("shapes", numbers);
  }

  /** Points the beams, `power` strong together. */
  beams(numbers: Float32Array, power: number) {
    this.power = power;
    this.put("beams", numbers);
  }

  /** Looks at another part of the page; the light so far moves along. */
  view(x: number, y: number, width: number, height: number) {
    const { seen } = this;
    if (x === seen.x && y === seen.y && width === seen.width && height === seen.height) return;
    this.seen = { x, y, width, height };
    for (const worker of this.workers) this.tell(worker, { kind: "view", x, y, width, height });
    if (width !== seen.width || height !== seen.height) return this.stir();
    this.moved[0] += (x - seen.x) / width;
    this.moved[1] -= (y - seen.y) / height;
    this.wake();
  }

  /** Whether anyone sees the page: light nobody sees is not traced. */
  run(shown: boolean) {
    this.shown = shown;
    this.direct();
  }

  /** Stops for good. */
  close() {
    for (const worker of this.workers) worker.terminate();
  }

  /** Draws the light found since the last frame; at rest the picture stays as it is. */
  frame() {
    const { gl, sheets } = this;
    if (!sheets || this.rested) return;
    const batches = this.ready.splice(0, BATCHES);
    // Light that is still on its way is waited for.
    if (batches.length > 0 || this.sent.beams.length === 0) this.unchanged++;
    this.direct();
    if (batches.length > 0) {
      const rays = batches.reduce((sum, batch) => sum + batch.rays, 0);
      gl.bindFramebuffer(gl.FRAMEBUFFER, sheets.fresh.target);
      gl.viewport(0, 0, ...this.size);
      gl.clearColor(0, 0, 0, 0);
      gl.clear(gl.COLOR_BUFFER_BIT);
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.ONE, gl.ONE);
      gl.useProgram(this.rays);
      this.bind(this.rays, "palette", this.palette, 0);
      gl.uniform2f(gl.getUniformLocation(this.rays, "middle"), this.size[0] / 2, this.size[1] / 2);
      gl.uniform1f(gl.getUniformLocation(this.rays, "strength"), (400 * this.power) / rays);
      batches.forEach((batch, i) => this.draw(batch, i));
      gl.disable(gl.BLEND);
      [sheets.now, sheets.before] = [sheets.before, sheets.now];
      gl.bindFramebuffer(gl.FRAMEBUFFER, sheets.now.target);
      gl.useProgram(this.keep);
      gl.bindVertexArray(this.empty);
      this.bind(this.keep, "before", sheets.before.texture, 0);
      this.bind(this.keep, "fresh", sheets.fresh.texture, 1);
      gl.uniform2f(gl.getUniformLocation(this.keep, "moved"), ...this.moved);
      gl.uniform1f(gl.getUniformLocation(this.keep, "share"), 1 - Math.min(STILL, Math.max(MOVING, 1 - 1 / (this.still + 1))));
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      this.moved = [0, 0];
      this.still++;
      this.spread(sheets.now, sheets.halo);
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, ...this.size);
    gl.useProgram(this.show);
    gl.bindVertexArray(this.empty);
    this.bind(this.show, "light", sheets.now.texture, 0);
    this.bind(this.show, "halo", sheets.halo[0].texture, 1);
    gl.uniform3f(gl.getUniformLocation(this.show, "paper"), ...this.paper);
    gl.uniform1f(gl.getUniformLocation(this.show, "dark"), this.dark);
    gl.uniform2f(gl.getUniformLocation(this.show, "moved"), ...this.moved);
    gl.uniform4fv(gl.getUniformLocation(this.show, "quiet"), this.quiet);
    gl.uniform1i(gl.getUniformLocation(this.show, "quiets"), this.quiets);
    gl.uniform1f(gl.getUniformLocation(this.show, "feather"), FEATHER * this.ratio);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }

  /** Spreads the light of `from` over ever wider halos and gathers them in the first. */
  private spread(from: Sheet, halo: Sheet[]) {
    const { gl } = this;
    const pass = (program: WebGLProgram, source: Sheet, into: Sheet) => {
      gl.bindFramebuffer(gl.FRAMEBUFFER, into.target);
      gl.viewport(0, 0, ...into.size);
      gl.useProgram(program);
      this.bind(program, "light", source.texture, 0);
      gl.uniform2f(gl.getUniformLocation(program, "step"), 1 / source.size[0], 1 / source.size[1]);
      gl.uniform1f(gl.getUniformLocation(program, "strength"), HALO);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    };
    halo.forEach((sheet, i) => pass(this.halve, halo[i - 1] ?? from, sheet));
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.CONSTANT_ALPHA);
    gl.blendColor(0, 0, 0, 1 - HALO);
    for (let i = halo.length - 1; i > 0; i--) pass(this.double, halo[i], halo[i - 1]);
    gl.disable(gl.BLEND);
  }

  /** Tells the tracers what stands in the light, or the beams, when they are others than before. */
  private put(kind: "shapes" | "beams", numbers: Float32Array) {
    if (same(numbers, this.sent[kind])) return;
    this.sent[kind] = numbers;
    for (const worker of this.workers) this.tell(worker, { kind, numbers });
    this.stir();
  }

  /** The scene changed: the light so far soon gives way to the new one. */
  private stir() {
    this.still = 0;
    this.wake();
  }

  /** The picture changes: there is light to gather. */
  private wake() {
    this.unchanged = 0;
    this.changed = performance.now();
    this.direct();
  }

  /** Whether the picture is as good as it gets. */
  private get rested() {
    return this.unchanged > GATHER || (this.unchanged > FEW && performance.now() - this.changed > LONGEST);
  }

  /** Lets the tracers work while the picture changes and is seen, and rest otherwise. */
  private direct() {
    const working = this.shown && !this.rested;
    if (working === this.working) return;
    this.working = working;
    for (const worker of this.workers) this.tell(worker, { kind: "run", on: working });
  }

  private tell(worker: Worker, order: Order, transfer: Transferable[] = []) {
    worker.postMessage(order, transfer);
  }

  private draw({ worker, buffer, count }: { worker: Worker; buffer: ArrayBuffer; count: number }, slot: number) {
    const { gl } = this;
    this.lines[slot] ??= this.line();
    const { array, buffer: held } = this.lines[slot];
    gl.bindVertexArray(array);
    gl.bindBuffer(gl.ARRAY_BUFFER, held);
    gl.bufferData(gl.ARRAY_BUFFER, new Uint8Array(buffer, 0, count * SEGMENT), gl.STREAM_DRAW);
    gl.drawArraysInstanced(gl.LINES, 0, 2, count);
    this.tell(worker, { kind: "buffer", buffer }, [buffer]);
  }

  private line() {
    const { gl } = this;
    const [array, buffer] = [gl.createVertexArray(), gl.createBuffer()];
    gl.bindVertexArray(array);
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 4, gl.SHORT, false, SEGMENT, 0);
    gl.vertexAttribDivisor(0, 1);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribIPointer(1, 2, gl.UNSIGNED_SHORT, SEGMENT, 8);
    gl.vertexAttribDivisor(1, 1);
    return { array, buffer };
  }

  private dye(palette: Float32Array) {
    const { gl } = this;
    gl.bindTexture(gl.TEXTURE_2D, this.palette);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGB32F, NANOMETERS, 1, 0, gl.RGB, gl.FLOAT, palette);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
  }

  private sheet(size: [number, number]): Sheet {
    const { gl } = this;
    const [texture, target] = [gl.createTexture(), gl.createFramebuffer()];
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA16F, ...size);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.bindFramebuffer(gl.FRAMEBUFFER, target);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
    return { texture, target, size };
  }

  private bind(program: WebGLProgram, name: string, texture: WebGLTexture, unit: number) {
    const { gl } = this;
    gl.activeTexture(gl.TEXTURE0 + unit);
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.uniform1i(gl.getUniformLocation(program, name), unit);
    gl.activeTexture(gl.TEXTURE0);
  }

  private program(vertex: string, fragment: string) {
    const { gl } = this;
    const program = gl.createProgram();
    for (const [kind, source] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]] as const) {
      const shader = gl.createShader(kind)!;
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader) ?? "a shader does not compile");
      gl.attachShader(program, shader);
    }
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) ?? "a program does not link");
    return program;
  }
}
