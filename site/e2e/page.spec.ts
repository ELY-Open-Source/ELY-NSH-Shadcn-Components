import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";
import components from "../../manifest.json" with { type: "json" };

/** The points of scrolling from one component of the ring to the next, and the share of a plate below its component. */
const STEP = 14;
const STRIP = 0.1;
const SCREENS = [
  { width: 1440, height: 900 },
  { width: 1024, height: 768 },
  { width: 390, height: 844 },
];

/** Opens the page and answers with the errors it runs into, all but the one `expected`. */
async function open(page: Page, expected = "") {
  const errors: string[] = [];
  page.on("pageerror", ({ message }) => message !== expected && errors.push(message));
  await page.goto("/");
  await expect(page.locator("#scheme")).toBeVisible();
  return errors;
}

/** Opens the page without its light, so that a frame is quick on any machine. */
async function openUnlit(page: Page) {
  await page.route(/spectra.*\.wasm/, (route) => route.abort());
  const errors = await open(page, "Failed to fetch");
  await expect.poll(() => page.evaluate(() => document.documentElement.classList.contains("unlit"))).toBe(true);
  return errors;
}

/** Scrolls through the whole page, a screen at a time, so that every part of it starts. */
async function pass(page: Page) {
  for (;;) {
    const more = await page.evaluate(() => {
      const before = scrollY;
      scrollBy({ top: innerHeight, behavior: "instant" });
      return scrollY > before;
    });
    await page.waitForTimeout(120);
    if (!more) return;
  }
}

for (const viewport of SCREENS) {
  for (const colorScheme of ["light", "dark"] as const) {
    test(`the page is whole at ${viewport.width} by ${viewport.height}, ${colorScheme}`, async ({ page }) => {
      await page.setViewportSize(viewport);
      await page.emulateMedia({ colorScheme });
      const errors = await open(page);
      await pass(page);
      for (const heading of await page.getByRole("heading", { level: 2 }).all()) await expect(heading).not.toBeEmpty();
      expect(await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth), "points past the side").toBeLessThanOrEqual(0);
      expect(errors).toEqual([]);
    });
  }
}

for (const [colorScheme, script] of [["light", true], ["dark", true], ["light", false]] as const) {
  test(`the page has no accessibility fault a checker finds, ${colorScheme}${script ? "" : ", before its script runs"}`, async ({ page, browserName }) => {
    test.skip(browserName !== "chromium", "the same page in every engine");
    await page.emulateMedia({ colorScheme, reducedMotion: "reduce" });
    if (!script) await page.route(/\/main-.*\.js/, (route) => route.abort());
    await open(page);
    // The scene is set up by the script.
    if (script) await expect(page.locator("#space[data-engine]")).toBeAttached();
    // The components in the frames have tests of their own.
    const { violations } = await new AxeBuilder({ page }).exclude("iframe").analyze();
    expect(violations.map(({ id, nodes }) => `${id}: ${nodes.map(({ target }) => target.join(" ")).join(", ")}`)).toEqual([]);
  });
}

test("with less motion the page stands still and is whole", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  const errors = await open(page);
  await page.mouse.move(640, 400);
  await page.mouse.wheel(0, 500);
  await page.waitForTimeout(300);
  expect(await page.evaluate(() => document.documentElement.classList.contains("lenis"))).toBe(false);
  await pass(page);
  expect(errors).toEqual([]);
});

test("the wheel moves the page smoothly", async ({ page, browserName }) => {
  test.skip(browserName !== "chromium", "wheel events differ between engines");
  await openUnlit(page);
  await page.mouse.move(640, 400);
  const places = page.evaluate(
    () =>
      new Promise<number[]>((done) => {
        const seen: number[] = [];
        const start = performance.now();
        requestAnimationFrame(function look() {
          if (seen.at(-1) !== scrollY) seen.push(scrollY);
          if (performance.now() - start < 2500) requestAnimationFrame(look);
          else done(seen);
        });
      }),
  );
  await page.mouse.wheel(0, 600);
  const seen = await places;
  // It passes through places on the way and stops where it was sent.
  expect(seen.filter((place) => place > 0 && place < 590).length, `${seen}`).toBeGreaterThan(1);
  expect(seen).toEqual(seen.toSorted((a, b) => a - b));
  expect(Math.abs(seen.at(-1)! - 600)).toBeLessThan(5);
  expect(await page.evaluate(() => document.documentElement.classList.contains("lenis"))).toBe(true);
});

test("a component on the ring is alive: a switch is thrown where it is seen", async ({ page, browserName }) => {
  test.skip(browserName !== "chromium", "the other engines lay the component over the scene");
  const errors = await openUnlit(page);
  const index = components.findIndex(({ name }) => name === "Switch");
  await page.evaluate(([index, step]) => scrollTo({ top: document.querySelector("#spectrum")!.getBoundingClientRect().top + scrollY + index * step, behavior: "instant" }), [index, STEP]);
  await expect(page.locator("#spectrum [role=slider]")).toHaveAttribute("aria-valuenow", String(index + 1));
  const slot = (await page.locator("#spectrum .slot").boundingBox())!;
  // The ring holds still under the pointer.
  await page.mouse.move(slot.x + slot.width / 2, slot.y + slot.height * 0.9);
  const frame = page.locator("#space iframe, #over iframe").first();
  await expect.poll(() => frame.evaluate((frame: HTMLIFrameElement) => !frame.inert), { timeout: 90_000 }).toBe(true);
  await page.waitForTimeout(1200);
  const thrown = () => frame.evaluate((frame: HTMLIFrameElement) => frame.contentDocument!.querySelector("[role=switch]")?.getAttribute("aria-checked"));
  const before = await thrown();
  const at = await frame.evaluate((frame: HTMLIFrameElement) => {
    const { left, top, width, height } = frame.contentDocument!.querySelector("[role=switch]")!.getBoundingClientRect();
    return { x: (left + width / 2) / frame.clientWidth, y: (top + height / 2) / frame.clientHeight };
  });
  await page.mouse.click(slot.x + at.x * slot.width, slot.y + at.y * slot.height * (1 - STRIP));
  await expect.poll(thrown).toBe(before === "true" ? "false" : "true");
  expect(errors).toEqual([]);
});
