import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";
import components from "../../manifest.json" with { type: "json" };
import copy from "../src/copy.json" with { type: "json" };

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

test("the page changes sides and keeps the side chosen", async ({ page }) => {
  const errors = await open(page);
  const worn = () => page.evaluate(() => [document.documentElement.dataset.scheme, getComputedStyle(document.documentElement).backgroundColor]);
  const [side, ground] = await worn();
  expect(side).toBe("dark");
  await page.locator("#scheme").click();
  await expect.poll(async () => (await worn())[0]).toBe("light");
  const chosen = await worn();
  expect(chosen[1]).not.toBe(ground);
  await page.reload();
  expect(await worn()).toEqual(chosen);
  expect(errors).toEqual([]);
});

test("the side changes at once, though the script is still on its way", async ({ page }) => {
  let arrive = () => {};
  const late = new Promise<void>((done) => (arrive = done));
  await page.route(/\/main-.*\.js/, async (route) => (await late, route.continue()));
  const errors: string[] = [];
  page.on("pageerror", ({ message }) => errors.push(message));
  // WebKit counts the page as loaded only with the script.
  await page.goto("/", { waitUntil: "domcontentloaded" });
  await page.locator("#scheme").click();
  await expect(page.locator("html")).toHaveAttribute("data-scheme", "light");
  arrive();
  await expect(page.locator("#space[data-engine]")).toBeAttached();
  await expect(page.locator("html")).toHaveAttribute("data-scheme", "light");
  expect(errors).toEqual([]);
});

for (const path of ["/", "/404.html"]) {
  test(`where nothing can be stored, ${path} still wears the side asked for`, async ({ page }) => {
    await page.addInitScript(() => Object.defineProperty(window, "localStorage", { get: () => { throw new DOMException("denied", "SecurityError"); } }));
    const errors: string[] = [];
    page.on("pageerror", ({ message }) => errors.push(message));
    await page.goto(path);
    await expect(page.locator("html")).toHaveAttribute("data-scheme", "dark");
    if (path === "/") {
      await page.locator("#scheme").click();
      await expect(page.locator("html")).toHaveAttribute("data-scheme", "light");
    }
    expect(errors).toEqual([]);
  });
}

for (const path of ["/", "/404.html"]) {
  for (const kept of ["blue", ""]) {
    test(`a side that is none, "${kept}", is not worn on ${path}`, async ({ page }) => {
      await page.addInitScript((kept) => sessionStorage.length || (localStorage.setItem("scheme", kept), sessionStorage.setItem("set", "1")), kept);
      const errors: string[] = [];
      page.on("pageerror", ({ message }) => errors.push(message));
      await page.goto(path);
      await expect(page.locator("html")).toHaveAttribute("data-scheme", "dark");
      if (path === "/") {
        await page.locator("#scheme").click();
        await expect(page.locator("html")).toHaveAttribute("data-scheme", "light");
        expect(await page.evaluate(() => localStorage.getItem("scheme"))).toBe("light");
      }
      expect(errors).toEqual([]);
    });
  }
}

for (const width of [320, 341, 390, 1440]) {
  test(`everything in the bar has room for a finger at ${width}`, async ({ page }) => {
    await page.setViewportSize({ width, height: 844 });
    await open(page);
    const boxes = await page.locator(".bar a:visible, .bar button").evaluateAll((all) => all.map((each) => each.getBoundingClientRect()).map(({ left, right }) => [left, right]));
    for (const [i, [left, right]] of boxes.entries()) {
      expect(left + 0.01, `${boxes}`).toBeGreaterThanOrEqual(i ? boxes[i - 1][1] : 0);
      expect(right, `${boxes}`).toBeLessThanOrEqual(width);
      expect(right - left + 0.01, `${boxes}`).toBeGreaterThanOrEqual(44);
    }
  });
}

for (const reducedMotion of ["no-preference", "reduce"] as const) {
  test(`the link to the themes lands where the wheel stands whole, motion: ${reducedMotion}`, async ({ page }) => {
    await page.emulateMedia({ reducedMotion });
    await page.goto("/");
    await expect(page.locator("#space[data-engine]")).toBeAttached();
    await page.locator('.bar a[href="#themes"]').click();
    const top = () => page.evaluate(() => document.querySelector("#themes")!.getBoundingClientRect().top / innerHeight);
    await expect.poll(async () => Math.abs((await top()) + 0.1)).toBeLessThan(0.01);
    await page.waitForTimeout(500);
    expect(await top()).toBeCloseTo(-0.1, 2);
  });
}

test("a link within the page rolls there without a jump, and takes the address and the focus along", async ({ page }) => {
  await openUnlit(page);
  await page.evaluate(() => {
    let last = scrollY;
    addEventListener("scroll", () => {
      if (scrollY < last - 5) document.documentElement.dataset.back = `${last} to ${scrollY}`;
      last = scrollY;
    });
  });
  await page.locator('.bar a[href="#themes"]').click();
  await expect.poll(() => page.evaluate(() => Math.abs(document.querySelector("#themes")!.getBoundingClientRect().top / innerHeight + 0.1))).toBeLessThan(0.002);
  expect(await page.evaluate(() => document.documentElement.dataset.back)).toBeUndefined();
  expect(await page.evaluate(() => [location.hash, document.activeElement?.id])).toEqual(["#themes", "themes"]);
});

test("less motion asked for while the page is open is heeded", async ({ page }) => {
  await open(page);
  await expect(page.locator("html.lenis")).toBeAttached();
  await page.emulateMedia({ reducedMotion: "reduce" });
  await expect(page.locator("html.lenis")).not.toBeAttached();
  await page.locator('.bar a[href="#themes"]').click();
  await page.waitForTimeout(3000);
  await expect(page.locator(".wheel")).toHaveAttribute("aria-valuenow", "1");
});

test("the ring stays where it stopped when motion is allowed again", async ({ page }) => {
  await openUnlit(page);
  const go = (index: number) => page.evaluate((past) => scrollTo({ top: document.querySelector("#spectrum")!.getBoundingClientRect().top + scrollY + past, behavior: "instant" }), index * STEP);
  const nm = page.locator("#spectrum [data-reading=nm]");
  await go(100);
  await expect(page.locator("#spectrum [role=slider]")).toHaveAttribute("aria-valuenow", "101");
  await go(180);
  await page.waitForFunction(() => document.querySelector("#spectrum [data-reading=nm]")!.textContent !== "480");
  await page.emulateMedia({ reducedMotion: "reduce" });
  await expect(nm).toHaveText("560");
  const seen = page.evaluate(
    () =>
      new Promise<string[]>((done) => {
        const seen = new Set<string>();
        const start = performance.now();
        requestAnimationFrame(function look() {
          seen.add(document.querySelector("#spectrum [data-reading=nm]")!.textContent!);
          if (performance.now() - start < 2000) requestAnimationFrame(look);
          else done([...seen]);
        });
      }),
  );
  await page.emulateMedia({ reducedMotion: "no-preference" });
  expect(await seen).toEqual(["560"]);
});

test("the wheel moves the page smoothly", async ({ page, browserName }) => {
  test.skip(browserName !== "chromium", "wheel events differ between engines");
  // The page's time is the test's: how long a frame really takes changes nothing.
  await page.clock.install();
  await openUnlit(page);
  await page.clock.pauseAt((await page.evaluate(() => Date.now())) + 60_000);
  const place = () => page.evaluate(() => scrollY);
  const now = () => page.evaluate(() => performance.now());
  const start = await now();
  await page.mouse.move(640, 400);
  await page.mouse.wheel(0, 600);
  const seen: number[] = [];
  await expect.poll(async () => (await page.clock.runFor(16), await place())).toBeGreaterThan(0);
  for (let frame = 0; frame < 6; frame++) {
    seen.push(await place());
    await page.clock.runFor(16);
  }
  // It passes through places on the way and stops where it was sent.
  expect(seen.filter((place) => place > 0 && place < 590).length, `${seen}`).toBe(seen.length);
  expect(new Set(seen).size, `${seen}`).toBe(seen.length);
  expect(seen).toEqual(seen.toSorted((a, b) => a - b));
  // Two and a half seconds after the wheel it is there.
  await page.clock.fastForward(Math.floor(2484 - ((await now()) - start)));
  await page.clock.runFor(16);
  expect(Math.abs((await place()) - 600)).toBeLessThan(5);
  expect(await page.evaluate(() => document.documentElement.classList.contains("lenis"))).toBe(true);
});

test("a component on the ring is alive: a switch is thrown where it is seen", async ({ page, browserName }) => {
  test.skip(browserName !== "chromium", "the other engines lay the component over the scene");
  // Without a graphics card each frame of the ring costs by its pixels.
  await page.setViewportSize({ width: 640, height: 480 });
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

test("the dashboard comes together and is alive: a range is chosen where it is seen", async ({ page, browserName }) => {
  test.skip(browserName !== "chromium", "the other engines lay the component over the scene");
  await page.setViewportSize({ width: 1440, height: 900 });
  const errors = await openUnlit(page);
  const to = (share: number) =>
    page.evaluate((share) => {
      const { top, height } = document.querySelector("#dashboard")!.getBoundingClientRect();
      scrollTo({ top: top + scrollY + (height - innerHeight) * share, behavior: "instant" });
    }, share);
  await to(0.3);
  const frame = page.locator(`iframe[title="${copy.dashboard_title}"]`);
  const inert = () => frame.evaluate((frame: HTMLIFrameElement) => frame.inert);
  const pieces = () => frame.evaluate((frame: HTMLIFrameElement) => frame.contentDocument?.querySelectorAll("[data-testid^=tile-]").length ?? 0);
  await expect.poll(pieces, { timeout: 90_000 }).toBe(7);
  expect(await inert(), "nothing can be pressed while the pieces fly").toBe(true);
  await to(0.95);
  await expect.poll(inert).toBe(false);
  await page.mouse.move(720, 450);
  await page.waitForTimeout(1200);
  const chosen = () => frame.evaluate((frame: HTMLIFrameElement) => [...frame.contentDocument!.querySelectorAll("[data-testid=tile-traffic] [role=radio]")].findIndex((each) => each.getAttribute("aria-checked") === "true"));
  expect(await chosen()).toBe(0);
  const at = await frame.evaluate((frame: HTMLIFrameElement) => {
    const { left, top, width, height } = frame.contentDocument!.querySelectorAll("[data-testid=tile-traffic] [role=radio]")[1].getBoundingClientRect();
    return { x: left + width / 2 - frame.clientWidth / 2, y: top + height / 2 - frame.clientHeight / 2, wide: frame.clientWidth, tall: frame.clientHeight };
  });
  const slot = (await page.locator("#dashboard .slot").boundingBox())!;
  const scale = Math.min(slot.width / at.wide, slot.height / at.tall, 1);
  await page.mouse.click(slot.x + slot.width / 2 + at.x * scale, slot.y + slot.height / 2 + at.y * scale);
  await expect.poll(chosen).toBe(1);
  expect(errors).toEqual([]);
});
