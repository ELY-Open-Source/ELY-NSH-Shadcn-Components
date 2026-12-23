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
  /** Counts the pictures taken. */
  pictures = 0;
  private points: [number, number] = [0, 0];
  private open = false;

  constructor(page: string, title: string, heard?: Heard) {
    this.surface = new Surface(drawable ? canvas : over, page, title, heard, "specimen");
    const { frame } = this.surface;
    if (drawable) frame.setAttribute("drawable", "");
    panes.set(frame, this);
    this.away();
  }

  /** Gives the app `width` by `height` points to lay itself out in. */
  resize(width: number, height: number) {
    if (width === this.points[0] && height === this.points[1]) return;
    this.points = [width, height];
    const { style } = this.surface.frame;
    [style.width, style.height] = [`${width}px`, `${height}px`];
    if (!drawable || !gl || !renderer) return;
    gl.deleteTexture(this.picture.sourceTexture as WebGLTexture | null);
    const texture = gl.createTexture();
    renderer.state.activeTexture(gl.TEXTURE0);
    renderer.state.bindTexture(gl.TEXTURE_2D, texture);
    const [wide, tall] = [Math.ceil(width * FINE), Math.ceil(height * FINE)];
    gl.texStorage2D(gl.TEXTURE_2D, Math.floor(Math.log2(Math.max(wide, tall))) + 1, gl.RGBA8, wide, tall);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    const sharp = gl.getExtension("EXT_texture_filter_anisotropic");
    if (sharp) gl.texParameteri(gl.TEXTURE_2D, sharp.TEXTURE_MAX_ANISOTROPY_EXT, 8);
    this.picture.sourceTexture = texture;
    canvas.requestPaint();
  }

  /** Takes its picture as it is now. */
  copy() {
    if (!gl || !renderer || !this.picture.sourceTexture) return;
    const [width, height] = this.points.map((points) => Math.ceil(points * FINE));
    renderer.state.activeTexture(gl.TEXTURE0);
    renderer.state.bindTexture(gl.TEXTURE_2D, this.picture.sourceTexture as WebGLTexture);
    renderer.state.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
    renderer.state.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
    gl.texElementSubImage2D(gl.TEXTURE_2D, 0, 0, 0, this.surface.frame, { width, height });
    gl.generateMipmap(gl.TEXTURE_2D);
    this.pictures++;
  }

  /** Whether it takes the pointer. */
  set live(live: boolean) {
    if (live === this.open) return;
    this.open = live;
    const { frame } = this.surface;
    frame.style.pointerEvents = live ? "auto" : "none";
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
