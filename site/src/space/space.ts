import { Matrix4, PerspectiveCamera, type Scene, WebGLRenderer } from "three";
import { onFrame } from "../clock.ts";
import type { Pane } from "./pane.ts";

/** How wide the camera looks, up and down. */
const VIEW = 32;

/** A part of the page with a scene of its own. The scene is in points around the middle of `place`, which lies at depth 0: there it covers the page exactly. */
export interface Show {
  place: HTMLElement;
  scene: Scene;
  /** The live surfaces that stand in it. */
  panes: Pane[];
  /** Moves the scene on, before `camera` draws it into its place on screen, `box`. */
  frame(now: number, delta: number, box: DOMRect, camera: PerspectiveCamera): void;
}

/** What browsers with HTML-in-Canvas add to a canvas and its context. */
export interface DrawableCanvas extends HTMLCanvasElement {
  onpaint: ((event: { changedElements: readonly Element[] }) => void) | null;
  requestPaint(): void;
  updateElementGeometry(element: Element, geometry: { canvasTransform: DOMMatrix }): void;
}
export interface DrawableContext extends WebGL2RenderingContext {
  texElementSubImage2D(target: number, level: number, x: number, y: number, element: Element, size: { width: number; height: number }): void;
}

export const canvas = document.querySelector<DrawableCanvas>("#space")!;

function open() {
  try {
    return new WebGLRenderer({ canvas, alpha: true, antialias: true, powerPreference: "high-performance" });
  } catch (error) {
    // Every section also stands without it: its live parts lie in the page.
    console.warn(error);
    document.documentElement.classList.add("flat");
    return null;
  }
}

/** Draws every scene of the page, or null where the browser cannot. */
export const renderer = open();
export const gl = renderer?.getContext() as DrawableContext | undefined;
/** Whether the page itself can be drawn on the canvas. */
export const drawable = gl !== undefined && "texElementSubImage2D" in gl && "updateElementGeometry" in canvas;

const camera = new PerspectiveCamera(VIEW, 1, 10, 20000);
const shows: Show[] = [];

/** Shows `show` while its place is on screen. */
export const show = (show: Show) => shows.push(show);

/** Points the camera so that depth 0 lies on the page where `box` is. */
function aim(box: DOMRect, width: number, height: number) {
  camera.aspect = box.width / box.height;
  camera.position.z = box.height / 2 / Math.tan((VIEW * Math.PI) / 360);
  camera.setViewOffset(box.width, box.height, -box.left, -box.top, width, height);
  camera.updateMatrixWorld();
}

/** From where the camera projects to, to points of the view. */
const onto = new Matrix4();

if (renderer) {
  renderer.autoClear = false;
  let drawn = false;
  let size = "";
  onFrame((now, delta) => {
    const [width, height] = [document.documentElement.clientWidth, innerHeight];
    const ratio = Math.min(devicePixelRatio, 2);
    if (size !== (size = `${width} ${height} ${ratio}`)) {
      renderer.setPixelRatio(ratio);
      renderer.setSize(width, height, false);
      onto.set(width / 2, 0, 0, width / 2, 0, -height / 2, 0, height / 2, 0, 0, 1, 0, 0, 0, 0, 1);
    }
    const seen = shows.flatMap((show) => {
      const box = show.place.getBoundingClientRect();
      const visible = box.bottom > 0 && box.top < height;
      if (!visible) for (const pane of show.panes) pane.away();
      return visible ? [{ show, box }] : [];
    });
    if (seen.length === 0 && !drawn) return;
    drawn = seen.length > 0;
    renderer.clear();
    for (const { show, box } of seen) {
      aim(box, width, height);
      show.frame(now, delta, box, camera);
      show.scene.updateMatrixWorld();
      for (const pane of show.panes) pane.settle(onto, camera);
      renderer.render(show.scene, camera);
    }
  });
}
