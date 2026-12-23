import { onFrame } from "./clock.ts";
import "./sections/hero.ts";
import "./sections/spectrum.ts";
import "./sections/card.ts";
import "./sections/finale.ts";
import { toggleScheme } from "./theme.ts";

document.querySelector("#scheme")!.addEventListener("click", toggleScheme);

const bar = document.querySelector(".bar")!;
onFrame(() => bar.classList.toggle("over", scrollY > innerHeight * 0.6));
