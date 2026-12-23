import { calm, clamp } from "../clock.ts";
import { exhibit } from "../light/bench.ts";
import { Bead } from "../light/bead.ts";
import { bright, pure } from "../light/spectrum.json";
import { scheme } from "../theme.ts";

/** One beam for each component: a degree and a nanometer apart. */
const COUNT = 360;
const FIRST = 380;
/** How long the light takes to meet, in milliseconds, and how far the fan turns while the page passes, in degrees. */
const FLIGHT = 1500;
const TURN = 50;
/** The width of a beam in points, and how strong it looks on either side: the ends of the spectrum shine more for the eye to see them as well. */
const WIDTH = 2.2;
const POWER = { dark: 0.0085, light: 0.016 };

const finale = document.querySelector<HTMLElement>("#finale")!;
const goal = finale.querySelector<HTMLElement>(".button")!;
const bead = new Bead(finale, finale.querySelector<SVGElement>(".bead")!);
let started = 0;

exhibit({
  element: finale,
  light(scene) {
    const { left, top, width, height } = goal.getBoundingClientRect();
    if (top > innerHeight * 0.92) started = 0;
    else started ||= performance.now();
    if (!started) return;
    bead.light(scene);
    const [x, y] = [left + width / 2, top + scrollY + height / 2];
    const reach = Math.hypot(document.documentElement.clientWidth, innerHeight) * 0.62;
    const share = calm ? 1 : clamp((performance.now() - started) / FLIGHT);
    const turned = (finale.getBoundingClientRect().top / innerHeight) * TURN;
    for (let i = 0; i < COUNT; i++) {
      const nanometer = clamp(FIRST + i, pure[0], pure[1]);
      const angle = ((i + turned) / COUNT) * Math.PI * 2;
      scene.beam({
        x: x + Math.cos(angle) * reach,
        y: y + Math.sin(angle) * reach,
        angle: angle + Math.PI,
        width: WIDTH,
        band: [nanometer, nanometer + 1],
        shown: [0, reach * share ** 1.7],
        power: POWER[scheme] / bright[i],
      });
    }
  },
});
