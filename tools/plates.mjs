// Engraves every component on a tile of site/src/sections/plates.webp: node tools/plates.mjs http://localhost:8791/gallery/
import { readFileSync, writeFileSync } from "node:fs";
import { chromium } from "playwright";
import { need, TALL, WIDE } from "../site/src/space/fit.ts";

const OUT = new URL("../site/src/sections/plates.webp", import.meta.url);
const COLUMNS = 12;
const TILE = [320, 180];
const PAGES = 6;
/** Charts draw themselves in; this is past it. */
const SETTLE = 900;

const manifest = JSON.parse(readFileSync(new URL("../manifest.json", import.meta.url), "utf8"));
const browser = await chromium.launch({ channel: "chrome" });
const left = manifest.map(({ number }, slot) => ({ number, slot }));
const shots = new Array(left.length);

async function shoot() {
  const page = await browser.newPage({ viewport: { width: WIDE, height: TALL }, colorScheme: "dark" });
  await page.goto(`${process.argv[2]}?bare&specimen&scheme=dark#${left[0].number}`);
  await page.waitForSelector("[data-testid=stage]", { timeout: 60000 });
  await page.evaluate(() => addEventListener("report", ({ detail }) => (window.shown = detail.shown)));
  for (let next = left.shift(), first = true; next; next = left.shift(), first = false) {
    await page.setViewportSize({ width: WIDE, height: TALL });
    await page.evaluate((page) => window.stage.set({ page }), next.number);
    if (!first) await page.waitForFunction((number) => window.shown === number, next.number, { timeout: 10000 }).catch(() => console.log(`${next.number} did not say it shows`));
    await page.waitForTimeout(150);
    const more = await page.getByTestId("stage").evaluate((stage, [code, wide, tall]) => new Function(`return ${code}`)()(stage, wide, tall), [need.toString(), WIDE, TALL]);
    if (more > 1) await page.setViewportSize({ width: Math.round(WIDE * more), height: Math.round(TALL * more) });
    await page.waitForTimeout(SETTLE);
    shots[next.slot] = (await page.screenshot()).toString("base64");
  }
  await page.close();
}
await Promise.all(Array.from({ length: PAGES }, shoot));

const page = await browser.newPage();
const made = await page.evaluate(
  async ([shots, columns, [width, height]]) => {
    const sheet = new OffscreenCanvas(columns * width, Math.ceil(shots.length / columns) * height);
    const paper = sheet.getContext("2d", { willReadFrequently: true });
    paper.imageSmoothingQuality = "high";
    for (const [i, shot] of shots.entries()) {
      const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${shot}`)).blob());
      const [x, y] = [(i % columns) * width, Math.floor(i / columns) * height];
      paper.drawImage(image, x, y, width, height);
      const tile = paper.getImageData(x, y, width, height);
      const ground = Math.max(...tile.data.slice(0, 3)) / 255;
      // What stands out from the ground, thin lines lifted so that they survive the size of a plate.
      for (let at = 0; at < tile.data.length; at += 4) {
        const bright = Math.max(tile.data[at], tile.data[at + 1], tile.data[at + 2]) / 255;
        tile.data.fill(255 * Math.max(0, (bright - ground) / (1 - ground)) ** 0.6, at, at + 3);
      }
      paper.putImageData(tile, x, y);
    }
    const bytes = new Uint8Array(await (await sheet.convertToBlob({ type: "image/webp", quality: 0.72 })).arrayBuffer());
    let text = "";
    for (let i = 0; i < bytes.length; i += 8192) text += String.fromCharCode(...bytes.subarray(i, i + 8192));
    return { data: btoa(text), size: [sheet.width, sheet.height] };
  },
  [shots, COLUMNS, TILE],
);
writeFileSync(OUT, Buffer.from(made.data, "base64"));
console.log(`site/src/sections/plates.webp ${made.size.join(" x ")}, ${Math.round((made.data.length * 0.75) / 1024)} KB`);
await browser.close();
