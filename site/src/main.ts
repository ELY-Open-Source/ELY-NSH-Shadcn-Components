import { onFrame } from "./clock.ts";
import "./sections/hero.ts";
import "./sections/spectrum.ts";
import "./sections/card.ts";
import "./sections/dashboard.ts";
import "./sections/finale.ts";

const bar = document.querySelector(".bar")!;
onFrame(() => bar.classList.toggle("over", scrollY > innerHeight * 0.6));
