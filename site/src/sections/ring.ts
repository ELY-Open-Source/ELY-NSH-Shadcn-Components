import { CanvasTexture, CustomBlending, DoubleSide, ExtrudeGeometry, Group, InstancedBufferAttribute, InstancedBufferGeometry, LinearMipmapLinearFilter, Mesh, OneFactor, OneMinusSrcAlphaFactor, PlaneGeometry, RedFormat, ShaderMaterial, Shape, Texture, Vector2, Vector3, Vector4 } from "three";
import colors from "../light/spectrum.json";
import { gl } from "../space/space.ts";

export const COUNT = colors.length;
/** The tiles of the engravings, across and down. */
const TILES = [12, 30];
/** The part of a plate below its component, for its label. */
export const STRIP = 0.1;
/** The plates in the ring, in the size of the one in front. */
const SMALL = 0.55;
/** How far apart the rim of the plate in front splits its light, in nanometers to each side. */
const SPLIT = 26;
/** How far from what is to be read the ring has its full light, in points. */
const FEATHER = 190;

const VERTEX = `
attribute float slot;
attribute vec3 tint;
uniform float at, radius, gap, lean, pull, thick, mirrored, front;
uniform vec2 large, small;
varying vec2 vAt, vSize;
varying vec3 vTint;
varying float vNear, vFace, vFar, vSlot, vDeep, vLoose;
void main() {
  float past = mod(slot - at + ${COUNT / 2}.0, ${COUNT}.0) - ${COUNT / 2}.0;
  float away = smoothstep(0.0, 1.0, abs(past));
  if ((abs(past) < 1.0) != (front > 0.5)) {
    gl_Position = vec4(0.0, 0.0, 2.0, 1.0);
    return;
  }
  // The ring opens around its foremost plate, which spins to face the page as it passes.
  float turned = sign(past) * away;
  float angle = radians(past) + turned * gap;
  float spin = -turned * ${Math.PI / 2};
  vec3 outward = vec3(sin(angle), 0.0, cos(angle));
  vec3 along = vec3(cos(angle), 0.0, -sin(angle));
  vec3 across = cos(spin) * along - sin(spin) * outward;
  vec3 facing = cos(spin) * outward + sin(spin) * along;
  vNear = 1.0 - away;
  vSize = mix(small, large, vNear);
  vDeep = (0.5 + position.y) * mirrored;
  vLoose = 1.0 - smoothstep(2.0, 34.0, abs(past));
  float height = position.y * vSize.y;
  height = mix(height, -vSize.y * 1.04 - height, mirrored);
  vec3 place = across * position.x * vSize.x + facing * (position.z - 0.5 * vNear) * thick + radius * outward;
  place += vec3(0.0, height, -radius);
  float tilt = lean * away;
  place.yz = vec2(place.y * cos(tilt) - place.z * sin(tilt), place.y * sin(tilt) + place.z * cos(tilt));
  place.z -= pull * away;
  vAt = position.xy + 0.5;
  vTint = tint;
  vSlot = slot;
  vFace = abs(normal.z);
  vFar = clamp(-place.z / (2.0 * radius), 0.0, 1.0);
  gl_Position = projectionMatrix * modelViewMatrix * vec4(place, 1.0);
}`;

const FRAGMENT = `
uniform sampler2D engravings, picture, labels;
uniform vec3 ground, low, high;
uniform vec4 quiet[2];
uniform float dark, developed, shown, blur, mirrored, feather;
varying vec2 vAt, vSize;
varying vec3 vTint;
varying float vNear, vFace, vFar, vSlot, vDeep, vLoose;
float inset(vec2 from, vec2 size, float radius) {
  vec2 past = abs(from) - size * 0.5 + radius;
  return radius - length(max(past, 0.0)) - min(max(past.x, past.y), 0.0);
}
float mark(vec2 at) {
  if (at.y < 0.0 || at.y > 1.0) return 0.0;
  vec2 tile = vec2(mod(vSlot, ${TILES[0]}.0), floor(vSlot / ${TILES[0]}.0));
  return smoothstep(0.06, 0.8, texture2D(engravings, (tile + vec2(at.x, 1.0 - at.y)) / vec2(${TILES.map((n) => `${n}.0`).join()})).r);
}
void main() {
  // Lines get no thinner than a pixel far away; they get weaker.
  float edge = inset((vAt - 0.5) * vSize, vSize, vSize.x * 0.028);
  float pixel = max(1.4, fwidth(edge) * 1.2);
  float rim = (1.0 - smoothstep(0.0, pixel, edge)) * 1.4 / pixel;
  float glow = exp(-max(edge, 0.0) / (vSize.x * 0.07));
  vec2 inner = vec2(vAt.x, (vAt.y - ${STRIP}) / ${1 - STRIP});
  vec3 cut = blur > 0.001 ? vec3(mark(inner - vec2(blur, 0.0)), mark(inner), mark(inner + vec2(blur, 0.0))) : vec3(mark(inner));
  // The surface develops from its engraving behind a line of light.
  float is = 1.0 - step(0.5, abs(vSlot - shown));
  float front = developed * 1.1;
  float live = is * smoothstep(0.0, 0.08, front - vAt.x);
  float scan = is * exp(-pow((front - 0.05 - vAt.x) / 0.012, 2.0)) * step(0.001, developed) * step(developed, 0.999);
  float fade = mix(1.0, 0.22, sqrt(vFar)) * mix(1.0, mix(0.3 * pow(1.0 - vDeep, 2.5), 0.26 * pow(1.0 - vDeep, 7.0), vNear), mirrored);
  // The ring keeps quiet behind what is to be read.
  for (int i = 0; i < 2; i++) fade *= mix(mix(0.09, 1.0, smoothstep(0.0, 1.0, length(max(abs(gl_FragCoord.xy - quiet[i].xy) - quiet[i].zw, 0.0)) / feather)), 1.0, vNear * (1.0 - mirrored));
  // The rim of the chosen plate splits the light: a little bluer at one end, redder at the other.
  vec3 tint = mix(vTint, mix(low, high, vAt.x), vNear * 0.75);
  float body = vNear * vNear * 0.94;
  vec3 light = tint * mix(0.9, 0.006 + glow * mix(0.05, 0.1, vNear) + rim * mix(0.5, 0.85, vNear), vFace);
  light += mix(vTint, vec3(1.0), vNear * 0.55) * cut * mix(0.07 + 0.38 * vLoose, 0.62, vNear) * (1.0 - live) * vFace;
  light += mix(vTint, vec3(1.0), 0.6) * scan;
  vec4 label = texture2D(labels, vec2(vAt.x, (mod(vSlot, 2.0) + 1.0 - vAt.y / ${STRIP}) * 0.5)) * step(vAt.y, ${STRIP}) * vNear * vFace;
  light += mix(vTint, vec3(1.0), 0.35) * label.a * 0.8;
  float most = max(light.r, max(light.g, light.b));
  // On dark glass light adds; on white it stains.
  vec4 lit = vec4(light, 0.0);
  float strength = 1.0 - exp(-most * 1.5);
  vec4 stained = vec4(mix(vTint * vTint * 0.82, vec3(0.1), label.a * 0.7 + max(cut.g * (1.0 - live), 0.0) * 0.5 * vNear) * strength, strength);
  vec4 shade = mix(stained, lit, dark) * fade;
  vec4 plate = vec4(ground, 1.0) * body * vFace * fade;
  plate = plate * (1.0 - shade.a) + shade;
  vec4 page = inner.y >= 0.0 ? texture2D(picture, vec2(inner.x, 1.0 - inner.y), -0.5) * live * vFace * fade * smoothstep(0.0, 0.07, inner.y) : vec4(0.0);
  gl_FragColor = plate * (1.0 - page.a) + page;
}`;

/** The light the chosen plate throws around it. */
const AURA = `
uniform vec3 hue;
uniform vec2 large;
uniform float dark, strength;
varying vec2 from;
void main() {
  vec2 past = max(abs(from) - large * 0.5, 0.0);
  float light = exp(-length(past) / (large.x * 0.16)) * strength;
  gl_FragColor = mix(vec4(hue * light * 0.2, light * 0.2), vec4(hue * light * 0.34, 0.0), dark);
}`;
const AROUND = `
varying vec2 from;
void main() { from = position.xy; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }`;

export const rgb = (hex: string) => [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16) / 255) as [number, number, number];

/** A slab with round corners, one by one by one. */
function slab() {
  const [wide, radius] = [1.6, 0.045];
  const [x, y] = [wide / 2, 0.5];
  const shape = new Shape().moveTo(-x + radius, -y).lineTo(x - radius, -y).quadraticCurveTo(x, -y, x, -y + radius).lineTo(x, y - radius).quadraticCurveTo(x, y, x - radius, y).lineTo(-x + radius, y).quadraticCurveTo(-x, y, -x, y - radius).lineTo(-x, -y + radius).quadraticCurveTo(-x, -y, -x + radius, -y);
  return new ExtrudeGeometry(shape, { depth: 1, bevelEnabled: false, curveSegments: 5 }).translate(0, 0, -0.5).scale(1 / wide, 1, 1);
}

/** The ring: a glass plate for each nanometer of visible light, one degree apart, each engraved with its component. */
export class Ring {
  readonly group = new Group();
  private readonly uniforms = {
    at: { value: 0 },
    radius: { value: 1 },
    gap: { value: 0.27 },
    lean: { value: 0.3 },
    pull: { value: 0 },
    thick: { value: 1 },
    large: { value: new Vector2(1, 1) },
    small: { value: new Vector2(1, 1) },
    engravings: { value: null as Texture | null },
    picture: { value: null as Texture | null },
    labels: { value: null as Texture | null },
    ground: { value: new Vector3() },
    low: { value: new Vector3() },
    high: { value: new Vector3() },
    quiet: { value: [new Vector4(), new Vector4()] },
    feather: { value: 1 },
    dark: { value: 1 },
    developed: { value: 0 },
    shown: { value: -1 },
    blur: { value: 0 },
    hue: { value: new Vector3() },
    strength: { value: 1 },
  };
  private readonly pair: InstancedBufferGeometry;
  private readonly paper = document.createElement("canvas");
  private readonly labels = new CanvasTexture(this.paper);
  private written = "";

  constructor(picture: Texture) {
    const slots = Float32Array.from({ length: COUNT }, (_, slot) => slot);
    const body = slab();
    this.pair = this.instances(body, new Float32Array(2));
    const all = this.instances(body, slots);
    this.uniforms.picture.value = picture;
    this.uniforms.labels.value = this.labels;
    this.labels.flipY = false;
    const plate = (geometry: InstancedBufferGeometry, front: number, mirrored: number) => this.mesh(geometry, new ShaderMaterial({ vertexShader: VERTEX, fragmentShader: FRAGMENT, uniforms: { ...this.uniforms, front: { value: front }, mirrored: { value: mirrored } } }));
    this.group.add(plate(all, 0, 1), plate(all, 0, 0), plate(this.pair, 1, 1), this.mesh(new PlaneGeometry(1, 1), new ShaderMaterial({ vertexShader: AROUND, fragmentShader: AURA, uniforms: this.uniforms })), plate(this.pair, 1, 0));
    this.group.children.forEach((mesh, order) => (mesh.renderOrder = order));
  }

  /** Gives the plates their engravings. */
  async engrave(url: string) {
    const answer = await fetch(url);
    if (!answer.ok) throw new Error(`${answer.status} ${url}`);
    const blob = await answer.blob();
    const whole = await createImageBitmap(blob, { colorSpaceConversion: "none" });
    const most = gl!.getParameter(gl!.MAX_TEXTURE_SIZE) as number;
    const image = whole.height > most ? await createImageBitmap(whole, { resizeHeight: most, resizeWidth: Math.floor((whole.width * most) / whole.height) }) : whole;
    const texture = new Texture(image);
    [texture.format, texture.flipY, texture.minFilter, texture.anisotropy, texture.needsUpdate] = [RedFormat, false, LinearMipmapLinearFilter, 4, true];
    this.uniforms.engravings.value = texture;
  }

  /** Makes the plate in front `width` by `height` points, and all else in proportion. */
  resize(width: number, height: number) {
    const { large, small, radius, pull, thick } = this.uniforms;
    if (large.value.x === width && large.value.y === height) return;
    large.value.set(width, height);
    small.value.set(width * SMALL, height * SMALL);
    [radius.value, pull.value, thick.value] = [width * 2.35, width * 0.42, Math.max(2, width * 0.008)];
    const aura = this.group.children[3] as Mesh;
    aura.geometry.dispose();
    aura.geometry = new PlaneGeometry(width * 2.4, width * 2.1);
    this.written = "";
  }

  /** Dims the ring behind `places`, in points of a view `height` tall with `ratio` pixels a point. */
  hush(places: DOMRect[], height: number, ratio: number) {
    this.uniforms.feather.value = FEATHER * ratio;
    places.forEach((box, i) => this.uniforms.quiet.value[i].set(box.left + box.width / 2, height - box.top - box.height / 2, box.width / 2, box.height / 2).multiplyScalar(ratio));
  }

  color(ground: string, dark: boolean) {
    this.uniforms.ground.value.set(...rgb(ground));
    this.uniforms.dark.value = dark ? 1 : 0;
  }

  /** Turns to plate `at`; `speed` is in plates a second, `developed` how much of plate `shown` is live. */
  turn(at: number, speed: number, shown: number, developed: number, name: (slot: number) => [string, string]) {
    const { uniforms } = this;
    uniforms.at.value = at;
    uniforms.shown.value = shown;
    uniforms.developed.value = developed;
    uniforms.blur.value = Math.min(0.03, Math.abs(speed) * 0.0007);
    const low = Math.floor(at);
    const near = at - low < 0.5 ? low : low + 1;
    const two = [near === low ? low + 1 : low, near].map((slot) => (slot + COUNT) % COUNT);
    const attributes = this.pair.attributes as Record<"slot" | "tint", InstancedBufferAttribute>;
    if (attributes.slot.array[0] !== two[0] || attributes.slot.array[1] !== two[1]) {
      attributes.slot.set(two);
      attributes.tint.set(two.flatMap((slot) => rgb(colors[slot])));
      attributes.slot.needsUpdate = attributes.tint.needsUpdate = true;
    }
    const tint = (slot: number) => rgb(colors[Math.min(COUNT - 1, Math.max(0, slot))]);
    uniforms.hue.value.set(...tint(near));
    uniforms.low.value.set(...tint(near - SPLIT));
    uniforms.high.value.set(...tint(near + SPLIT));
    uniforms.strength.value = 1 - Math.min(1, Math.abs(at - near) * 1.6);
    this.write(two, name);
  }

  /** Writes the labels of the plates in front, the even one above. */
  private write(slots: number[], name: (slot: number) => [string, string]) {
    const wide = Math.round(this.uniforms.large.value.x);
    const key = `${wide} ${[...slots].sort((a, b) => a - b).join()}`;
    if (key === this.written) return;
    this.written = key;
    const tall = Math.round(this.uniforms.large.value.y * STRIP);
    if (this.paper.width !== wide * 2 || this.paper.height !== tall * 4) {
      [this.paper.width, this.paper.height] = [wide * 2, tall * 4];
      this.labels.dispose();
    }
    const pen = this.paper.getContext("2d")!;
    pen.setTransform(2, 0, 0, 2, 0, 0);
    pen.clearRect(0, 0, wide, tall * 2);
    pen.font = '500 12px "Geist Mono"';
    pen.fillStyle = "#fff";
    pen.textBaseline = "middle";
    for (const slot of slots) {
      const [left, right] = name(slot);
      const y = tall * (slot % 2) + tall * 0.38;
      pen.textAlign = "left";
      pen.fillText(left, wide * 0.05, y);
      pen.textAlign = "right";
      pen.fillText(right, wide * 0.95, y);
    }
    this.labels.needsUpdate = true;
  }

  private instances(body: ExtrudeGeometry, slots: Float32Array) {
    const geometry = new InstancedBufferGeometry();
    geometry.setAttribute("position", body.getAttribute("position"));
    geometry.setAttribute("normal", body.getAttribute("normal"));
    geometry.setAttribute("slot", new InstancedBufferAttribute(slots, 1));
    geometry.setAttribute("tint", new InstancedBufferAttribute(Float32Array.from([...slots].flatMap((slot) => rgb(colors[slot]))), 3));
    geometry.instanceCount = slots.length;
    return geometry;
  }

  private mesh(geometry: InstancedBufferGeometry | PlaneGeometry, material: ShaderMaterial) {
    Object.assign(material, { transparent: true, depthTest: false, depthWrite: false, side: DoubleSide, blending: CustomBlending, blendSrc: OneFactor, blendDst: OneMinusSrcAlphaFactor });
    const mesh = new Mesh(geometry, material);
    mesh.frustumCulled = false;
    return mesh;
  }
}
