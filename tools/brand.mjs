// Draws the icons of the website and the gallery and shoots the picture links show: node tools/brand.mjs http://localhost:8791/
import { readFileSync, writeFileSync } from "node:fs";
import { chromium } from "playwright";

const OUT = new URL("../site/public/", import.meta.url);
const { colors } = JSON.parse(readFileSync(new URL("../site/src/light/spectrum.json", import.meta.url), "utf8"));

/** Three lines, the middle one the spectrum. */
const stops = colors.filter((_, i) => i % 40 === 20).map((color, i, all) => `<stop offset="${(i / (all.length - 1)).toFixed(3)}" stop-color="${color}"/>`).join("");
const icon = (corner) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><defs><linearGradient id="s">${stops}</linearGradient></defs><rect width="64" height="64" rx="${corner}" fill="#0a0a0a"/><path fill="#fafafa" d="M14 15h36v7H14zM14 42h36v7H14z"/><path fill="url(#s)" d="M14 28.500h24v7H14z"/></svg>\n`;
writeFileSync(new URL("icon.svg", OUT), icon(14));

const browser = await chromium.launch({ channel: "chrome", args: ["--use-angle=d3d11", "--enable-gpu"] });
for (const [side, corner, path] of [[180, 0, new URL("icon-180.png", OUT)], [1024, 14, new URL("../gallery/icon.png", import.meta.url)]]) {
  const page = await browser.newPage({ viewport: { width: side, height: side } });
  await page.setContent(`<style>body{margin:0;background:transparent}svg{display:block;width:${side}px}</style>${icon(corner)}`);
  writeFileSync(path, await page.screenshot({ omitBackground: true }));
}

const page = await browser.newPage({ viewport: { width: 1200, height: 630 }, colorScheme: "dark" });
await page.goto(process.argv[2]);
await page.addStyleTag({ content: "nav, #scheme, aside, .hero .lead, .hero .actions, .skip { display: none !important } .hero { min-height: 630px !important; padding-bottom: 44px !important } .numerals { margin-block: 0 8px !important } h1 { font-size: 72px !important; white-space: nowrap }" });
await page.waitForTimeout(9000);
writeFileSync(new URL("social.jpg", OUT), await page.screenshot({ type: "jpeg", quality: 88 }));
await browser.close();
