import { ExternalTexture, Matrix4, Object3D, type PerspectiveCamera } from "three";
import { Surface, type Heard } from "../surface.ts";
import { canvas, drawable, gl, renderer } from "./space.ts";

/** How many pixels its picture has per point: enough for text on a slant. */
const FINE = 2;

const over = document.querySelector<HTMLElement>("#over")!;
const panes = new Map<Element, Pane>();
if (drawable) canvas.onpaint = ({ changedElements }) => changedElements.forEach((element) => panes.get(element)?.copy());

/** A live surface in space: its picture for a material to show, and the pointer passed on to it where it stands. Where the page cannot be drawn on a canvas, it lies over the canvas in the same place. */
export class Pane {
  readonly surface: Surface;
  /** Its middle and slant; it is `width` by `height` in the scene's points. */
  readonly stand = new Object3D();
  width = 1;
  height = 1;
  /** Its picture with premultiplied alpha, empty where it lies over the canvas. */
  readonly picture = new ExternalTexture();
  /** The picture held when its colors last changed, to fade from. */
  readonly past = new ExternalTexture();
  /** Counts the pictures taken. */
  pictures = 0;
  private points: [number, number] = [0, 0];
  private open = false;

  constructor(page: string, title: string, form: "clear" | "specimen", heard?: Heard) {
    this.surface = new Surface(drawable ? canvas : over, page, title, form, heard);
    const { frame } = this.surface;
    if (drawable) frame.setAttribute("drawable", "");
    else frame.style.opacity = "0";
    frame.inert = true;
    panes.set(frame, this);
  }

  /** Gives the app `width` by `height` points to lay itself out in. */
  resize(width: number, height: number) {
    if (width === this.points[0] && height === this.points[1]) return;
    this.points = [width, height];
    const { style } = this.surface.frame;
    [style.width, style.height] = [`${width}px`, `${height}px`];
    if (!drawable || !gl || !renderer) return;
    for (const { sourceTexture } of [this.picture, this.past]) gl.deleteTexture(sourceTexture as WebGLTexture | null);
    this.picture.sourceTexture = empty(...this.pixels());
    this.past.sourceTexture = null;
    canvas.requestPaint();
  }

  private pixels() {
    return this.points.map((points) => Math.ceil(points * FINE)) as [number, number];
  }

  /** Takes its picture as it is now. */
  copy() {
    if (!gl || !renderer || !this.picture.sourceTexture) return;
    const [width, height] = this.pixels();
    renderer.state.activeTexture(gl.TEXTURE0);
    renderer.state.bindTexture(gl.TEXTURE_2D, this.picture.sourceTexture as WebGLTexture);
    renderer.state.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
    renderer.state.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
    gl.texElementSubImage2D(gl.TEXTURE_2D, 0, 0, 0, this.surface.frame, { width, height });
    gl.generateMipmap(gl.TEXTURE_2D);
    this.pictures++;
  }

  /** Keeps its picture as the past one. */
  hold() {
    if (!gl || !renderer || !this.picture.sourceTexture) return;
    this.past.sourceTexture ??= empty(...this.pixels());
    const from = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, from);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, this.picture.sourceTexture as WebGLTexture, 0);
    gl.bindTexture(gl.TEXTURE_2D, this.past.sourceTexture as WebGLTexture);
    gl.copyTexSubImage2D(gl.TEXTURE_2D, 0, 0, 0, 0, 0, ...this.pixels());
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.deleteFramebuffer(from);
    renderer.resetState();
  }

  /** Whether it takes the pointer. */
  set live(live: boolean) {
    if (live === this.open) return;
    this.open = live;
    const { frame } = this.surface;
    frame.style.pointerEvents = live ? "auto" : "none";
    frame.inert = !live;
    if (!drawable) frame.style.opacity = live ? "1" : "0";
  }

  /** Leaves the scene. */
  away() {
    this.live = false;
  }

  /** Puts the page's side of it where the camera sees it. */
  settle(onto: Matrix4, camera: PerspectiveCamera) {
    if (!this.open) return;
    const [width, height] = this.points;
    PLACE.multiplyMatrices(onto, camera.projectionMatrix).multiply(camera.matrixWorldInverse).multiply(this.stand.matrixWorld);
    PLACE.multiply(FROM.set(this.width / width, 0, 0, -this.width / 2, 0, -this.height / height, 0, this.height / 2, 0, 0, 1, 0, 0, 0, 0, 1));
    if (drawable) canvas.updateElementGeometry(this.surface.frame, { canvasTransform: new DOMMatrix(PLACE.elements) });
    // Not every engine divides by w itself.
    else this.surface.frame.style.transform = `matrix3d(${PLACE.elements.map((number) => number / PLACE.elements[15]).join()})`;
  }
}

const [PLACE, FROM] = [new Matrix4(), new Matrix4()];

/** A texture of `width` by `height` pixels that stays sharp on a slant and far away. */
function empty(width: number, height: number) {
  const texture = gl!.createTexture();
  renderer!.state.activeTexture(gl!.TEXTURE0);
  renderer!.state.bindTexture(gl!.TEXTURE_2D, texture);
  gl!.texStorage2D(gl!.TEXTURE_2D, Math.floor(Math.log2(Math.max(width, height))) + 1, gl!.RGBA8, width, height);
  gl!.texParameteri(gl!.TEXTURE_2D, gl!.TEXTURE_MIN_FILTER, gl!.LINEAR_MIPMAP_LINEAR);
  gl!.texParameteri(gl!.TEXTURE_2D, gl!.TEXTURE_WRAP_S, gl!.CLAMP_TO_EDGE);
  gl!.texParameteri(gl!.TEXTURE_2D, gl!.TEXTURE_WRAP_T, gl!.CLAMP_TO_EDGE);
  const sharp = gl!.getExtension("EXT_texture_filter_anisotropic");
  if (sharp) gl!.texParameteri(gl!.TEXTURE_2D, sharp.TEXTURE_MAX_ANISOTROPY_EXT, 8);
  return texture;
}
