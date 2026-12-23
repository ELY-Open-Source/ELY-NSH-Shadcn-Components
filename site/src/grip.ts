/** Something that open space around it drags; `x` and `y` are in the view. */
export interface Grip {
  /** Whether it can be taken hold of at a point. */
  holds(x: number, y: number): boolean;
  start(x: number, y: number): void;
  /** Follows the pointer; answers how far it went, in units of its own. */
  move(x: number, y: number): number;
  /** Lets go of it at `speed`, in its units a millisecond. */
  end(speed: number): void;
}

/** How long before the pointer lets go its speed counts, and the least time to tell a speed from, in milliseconds. */
const LAST = 90;
const LEAST = 16;

const root = document.documentElement;
const free = (target: EventTarget | null) => target === root || target === document.body || (target as Element).matches?.("[data-grip]");
const grips: Grip[] = [];
let held: Grip | null = null;
let trail: { time: number; by: number }[] = [];

/** Lets the page be dragged where nothing on it takes the pointer. */
export const grip = (grip: Grip) => grips.push(grip);

addEventListener("pointerdown", ({ target, button, clientX, clientY }) => {
  if (!free(target) || button !== 0) return;
  held = grips.find((grip) => grip.holds(clientX, clientY)) ?? null;
  if (!held) return;
  trail = [];
  held.start(clientX, clientY);
  root.classList.add("grabbing");
});
addEventListener("pointermove", ({ target, clientX, clientY, timeStamp }) => {
  if (held) trail.push({ time: timeStamp, by: held.move(clientX, clientY) });
  else root.classList.toggle("grab", free(target) && grips.some((grip) => grip.holds(clientX, clientY)));
});
for (const end of ["pointerup", "pointercancel"] as const)
  addEventListener(end, ({ timeStamp }) => {
    if (!held) return;
    const recent = trail.filter(({ time }) => timeStamp - time < LAST);
    held.end(recent.reduce((sum, { by }) => sum + by, 0) / Math.max(LEAST, timeStamp - (recent[0]?.time ?? timeStamp)));
    held = null;
    root.classList.remove("grabbing");
  });
