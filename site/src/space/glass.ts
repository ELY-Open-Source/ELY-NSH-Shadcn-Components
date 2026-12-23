import { type BufferGeometry, CustomBlending, DoubleSide, type IUniform, Mesh, OneFactor, OneMinusSrcAlphaFactor, PlaneGeometry, ShaderMaterial } from "three";
import { drawable } from "./space.ts";

/** Whether live surfaces lie under the canvas; what is drawn behind them then leaves them open as `OPEN`. */
const OPEN = `const bool OPEN = ${!drawable};\n`;

/** A mesh of light or glass: drawn in order, its colors as they are on the page and premultiplied, so that it can add light, stain or cover. */
export function pane(geometry: BufferGeometry, vertexShader: string, fragmentShader: string, uniforms: Record<string, IUniform>) {
  const mesh = new Mesh(
    geometry,
    new ShaderMaterial({ vertexShader, fragmentShader: OPEN + fragmentShader, uniforms, transparent: true, depthTest: false, depthWrite: false, side: DoubleSide, blending: CustomBlending, blendSrc: OneFactor, blendDst: OneMinusSrcAlphaFactor }),
  );
  mesh.frustumCulled = false;
  return mesh;
}

/** Hands a fragment its place in points. */
export const PLAIN = `
varying vec2 from;
void main() {
  from = position.xy;
  gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
}`;

const AURA = `
uniform vec3 hue;
uniform vec2 large;
uniform float dark, strength;
varying vec2 from;
void main() {
  float far = length(max(abs(from) - large * 0.5, 0.0));
  float light = exp(-far / (large.x * 0.16)) * strength;
  if (OPEN && far == 0.0) light = 0.0;
  gl_FragColor = mix(vec4(hue * light * 0.2, light * 0.2), vec4(hue * light * 0.34, 0.0), dark);
}`;

/** The light something `large` throws around it, in the color `hue`. */
export const aura = (uniforms: Record<"hue" | "large" | "dark" | "strength", IUniform>) => pane(new PlaneGeometry(1, 1), PLAIN, AURA, uniforms);

/** Red, green and blue of a color such as `#1a2b3c`, from 0 to 1. */
export const rgb = (hex: string) => [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16) / 255) as [number, number, number];
