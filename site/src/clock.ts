import Lenis from "lenis";

const less = matchMedia("(prefers-reduced-motion: reduce)");
const smooth = () => (less.matches ? null : new Lenis({ autoRaf: false, lerp: 0.11 }));

/** Whether the visitor asks for less motion. */
export let calm = less.matches;
/** Smooth scrolling; the browser's own while less motion is asked for. */
export let lenis = smooth();

less.addEventListener("change", () => {
  lenis?.destroy();
  [calm, lenis] = [less.matches, smooth()];
});

/** Rolls to a link's place in the page, where the browser would jump there first. */
addEventListener("click", (event) => {
  const link = event.target instanceof Element && event.target.closest<HTMLAnchorElement>('a[href^="#"]');
  if (!lenis || !link || event.defaultPrevented || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
  const place = document.querySelector<HTMLElement>(link.hash)!;
  event.preventDefault();
  if (location.hash !== link.hash) history.pushState(null, "", link.hash);
  place.focus({ preventScroll: true });
  lenis.scrollTo(place);
});

type Tick = (now: number, delta: number) => void;
const ticks = new Set<Tick>();

/** Runs `tick` on every frame, after scrolling, with the time and what passed since the last frame in milliseconds. */
export function onFrame(tick: Tick) {
  ticks.add(tick);
  return () => ticks.delete(tick);
}

let last = performance.now();
requestAnimationFrame(function frame(now) {
  requestAnimationFrame(frame);
  const delta = Math.min(64, now - last);
  last = now;
  lenis?.raf(now);
  for (const tick of ticks) tick(now, delta);
});

/** `value` held between `low` and `high`. */
export const clamp = (value: number, low = 0, high = 1) => Math.min(high, Math.max(low, value));

/** The number between `from` and `to` at `share`. */
export const mix = (from: number, to: number, share: number) => from + (to - from) * share;

/** A number that follows its target as a damped spring does, whatever the frame rate. */
export class Spring {
  private speed = 0;
  constructor(
    public value: number,
    private readonly stiffness = 120,
    private readonly damping = 20,
    public target = value,
  ) {}

  /** Stands still at `value`. */
  hold(value: number) {
    [this.value, this.target, this.speed] = [value, value, 0];
  }

  /** Moves on by `delta` milliseconds; answers whether it still moves. */
  step(delta: number) {
    if (calm) {
      const moved = this.value !== this.target;
      [this.value, this.speed] = [this.target, 0];
      return moved;
    }
    for (let left = delta / 1000; left > 0; left -= 1 / 240) {
      const step = Math.min(left, 1 / 240);
      this.speed += ((this.target - this.value) * this.stiffness - this.speed * this.damping) * step;
      this.value += this.speed * step;
    }
    if (Math.abs(this.speed) < 1e-3 && Math.abs(this.target - this.value) < 1e-3) {
      const moved = this.value !== this.target;
      [this.value, this.speed] = [this.target, 0];
      return moved;
    }
    return true;
  }
}
