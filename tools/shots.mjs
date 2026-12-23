// Shoots gallery pages alone: node tools/shots.mjs URL OUT 0001,0013 [--phone] [--wide] [--light] [--dark] [--click "Open"] [--theme blue]
import { mkdirSync } from "node:fs";
import { chromium } from "playwright";

const [url, out, list, ...flags] = process.argv.slice(2);
const has = (flag) => flags.includes(flag);
const value = (flag) => (has(flag) ? flags[flags.indexOf(flag) + 1] : undefined);
const schemes = has("--light") ? ["light"] : has("--dark") ? ["dark"] : ["light", "dark"];
const width = has("--phone") ? 390 : has("--wide") ? 1280 : 760;
mkdirSync(out, { recursive: true });
const browser = await chromium.launch({ channel: "chrome" });
let failed = false;
for (const scheme of schemes) {
  const context = await browser.newContext({ viewport: { width, height: 900 }, deviceScaleFactor: has("--phone") ? 2 : 1, colorScheme: scheme, hasTouch: has("--phone"), isMobile: has("--phone") });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("console", (m) => m.type() === "error" && !m.text().includes("404") && errors.push(m.text()));
  await page.goto(`${url}?bare#${list.split(",")[0]}`, { waitUntil: "load" });
  await page.waitForFunction(() => window.stage, null, { timeout: 60000 });
  if (value("--theme")) await page.evaluate((theme) => window.stage.set({ theme }), value("--theme"));
  for (const number of list.split(",")) {
    await page.setViewportSize({ width, height: 900 });
    await page.evaluate((page) => window.stage.set({ page }), number);
    await page.waitForTimeout(900);
    const height = await page.getByTestId("stage").evaluate((e) => Math.ceil(e.getBoundingClientRect().height));
    await page.setViewportSize({ width, height: Math.min(4000, Math.max(200, height)) });
    await page.waitForTimeout(500);
    if (value("--click")) {
      const name = value("--click");
      await page.getByRole("button", { name, exact: true }).or(page.getByRole("combobox", { name, exact: true })).or(page.getByLabel(name, { exact: true })).first().click();
      await page.waitForTimeout(600);
    }
    await page.screenshot({ path: `${out}/${number}-${scheme}${has("--phone") ? "-phone" : ""}.png` });
    for (const error of errors) console.log(number, scheme, error.split("\n")[0]);
    failed ||= errors.splice(0).length > 0;
  }
  await context.close();
}
await browser.close();
process.exit(failed ? 1 : 0);
