import { onFrame, Spring } from "../clock.ts";
import { GLASS, type Scene } from "./scene.ts";

/** The radius of the glass bead under the pointer, in points. */
const SIZE = 34;

/** A glass bead that follows the pointer over `section` and bends the light there; its outline is drawn in `drawing`. */
export class Bead {
  private readonly x = new Spring(0, 170, 22);
  private readonly y = new Spring(0, 170, 22);
  private readonly size = new Spring(0, 150, 20);
  private readonly outline = document.createElementNS("http://www.w3.org/2000/svg", "circle");

  constructor(section: HTMLElement, drawing: SVGElement) {
    drawing.append(this.outline);
    section.addEventListener("pointermove", ({ pageX, pageY }) => {
      if (this.size.target === 0) [this.x.value, this.y.value] = [pageX, pageY];
      [this.x.target, this.y.target, this.size.target] = [pageX, pageY, SIZE];
    });
    section.addEventListener("pointerleave", () => (this.size.target = 0));
    onFrame((_, delta) => {
      for (const spring of [this.x, this.y, this.size]) spring.step(delta);
      const { left, top } = drawing.getBoundingClientRect();
      this.outline.setAttribute("transform", `translate(${this.x.value - left} ${this.y.value - top - scrollY})`);
      this.outline.setAttribute("r", String(Math.max(0, this.size.value)));
    });
  }

  /** Puts it in the light. */
  light(scene: Scene) {
    const size = this.size.value;
    if (size > 2) scene.rectangle(this.x.value - size, this.y.value - size, size * 2, size * 2, size, GLASS.crown);
  }
}
