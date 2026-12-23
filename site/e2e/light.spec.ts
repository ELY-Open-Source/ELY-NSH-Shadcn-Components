import { expect, type Page, test } from "@playwright/test";

/** What a page tells of its light. */
interface Heard {
  /** The answers of the tracers so far. */
  answers: number;
  /** The segments of the last answer, once asked for: six numbers each. */
  segments: number[] | null;
  /** When the page first set up a canvas to draw light on. */
  drawing: number | null;
  /** The places light is dimmed at, last told to the graphics card: the middle and half the size of each, in pixels. */
  quiet: number[];
}
declare global {
  interface Window {
    heard: Heard;
    lose: WEBGL_lose_context;
  }
}

/** Opens the page and listens to its tracers. */
async function open(page: Page) {
  await page.addInitScript(() => {
    window.heard = { answers: 0, segments: null, drawing: null, quiet: [] };
    const { uniform4fv } = WebGL2RenderingContext.prototype;
    WebGL2RenderingContext.prototype.uniform4fv = function (this: WebGL2RenderingContext, ...told: Parameters<typeof uniform4fv>) {
      if ((this.canvas as HTMLCanvasElement).id === "light") window.heard.quiet = [...told[1]];
      uniform4fv.apply(this, told);
    } as typeof uniform4fv;
    const { getContext } = HTMLCanvasElement.prototype;
    HTMLCanvasElement.prototype.getContext = function (this: HTMLCanvasElement, ...asked: unknown[]) {
      if (this.id === "light") window.heard.drawing ??= performance.now();
      return getContext.apply(this, asked as Parameters<typeof getContext>);
    } as typeof getContext;
    const { set } = Object.getOwnPropertyDescriptor(Worker.prototype, "onmessage")!;
    Object.defineProperty(Worker.prototype, "onmessage", {
      set(this: Worker, handler: (event: MessageEvent) => void) {
        set!.call(this, (event: MessageEvent) => {
          if (event.data?.kind === "segments") {
            window.heard.answers++;
            if (window.heard.segments) window.heard.segments = [...new Int16Array(event.data.buffer, 0, event.data.count * 6)];
          }
          handler.call(this, event);
        });
      },
    });
  });
  await page.goto("/");
}

const answers = (page: Page) => page.evaluate(() => window.heard.answers);
const unlit = (page: Page) => page.evaluate(() => document.documentElement.classList.contains("unlit"));

/** Waits until the tracers were silent for a second. */
async function rest(page: Page) {
  let before = -1;
  const silent = async () => before === (before = await answers(page));
  await expect.poll(silent, { intervals: [1000], timeout: 180_000 }).toBe(true);
  return before;
}

test("the words are painted before anything is set up to draw", async ({ page }) => {
  await open(page);
  await expect.poll(() => answers(page)).toBeGreaterThan(0);
  const { painted, drawing } = await page.evaluate(() => ({ painted: performance.getEntriesByName("first-contentful-paint")[0].startTime, drawing: window.heard.drawing! }));
  expect(drawing).toBeGreaterThan(painted);
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
});

test("the light rests once nothing changes, and wakes when something does", async ({ page }) => {
  // Without a graphics card its last frames take minutes.
  test.setTimeout(480_000);
  await open(page);
  await expect.poll(() => answers(page)).toBeGreaterThan(0);
  const still = await rest(page);
  await page.mouse.wheel(0, 200);
  await expect.poll(() => answers(page)).toBeGreaterThan(still);
  const again = await rest(page);
  await page.locator("#scheme").click();
  await expect.poll(() => answers(page)).toBeGreaterThan(again);
});

test("without its tracer the page shows its version without light", async ({ page }) => {
  await page.route(/spectra.*\.wasm/, (route) => route.abort());
  await open(page);
  await expect.poll(() => unlit(page)).toBe(true);
  await expect(page.locator("#light")).toBeHidden();
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
});

test("one tracer that fails puts the light out, not half of it", async ({ page }) => {
  let asked = 0;
  await page.route(/spectra.*\.wasm/, (route) => (asked++ === 0 ? route.fulfill({ status: 503 }) : route.continue()));
  await open(page);
  await expect.poll(() => unlit(page)).toBe(true);
  await expect(page.locator("#light")).toBeHidden();
  const before = await answers(page);
  await page.waitForTimeout(1000);
  expect(await answers(page)).toBe(before);
});

test("light that comes late still comes, and the page does without until then", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.route(/spectra.*\.wasm/, async (route) => {
    await new Promise((done) => setTimeout(done, 8000));
    await route.continue();
  });
  await open(page);
  await expect.poll(() => unlit(page)).toBe(true);
  await expect.poll(() => unlit(page)).toBe(false);
  await expect(page.locator("#light")).toBeVisible();
  // The tracers have two buffers each: they go on answering only while the page draws what they found.
  await expect.poll(() => answers(page)).toBeGreaterThan(30);
});

test("zoomed in, light is dimmed where the words are", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await open(page);
  await expect.poll(() => answers(page)).toBeGreaterThan(0);
  // How far from the middle of the menu, the first thing to read, light is dimmed, in pixels.
  const off = () =>
    page.evaluate(() => {
      const { left, width } = document.querySelector("[data-quiet]")!.getBoundingClientRect();
      return Math.abs(window.heard.quiet[0] - (left + width / 2) * devicePixelRatio);
    });
  await expect.poll(off).toBeLessThan(1);
  // At 150 % the page has fewer points on as many pixels.
  const session = await page.context().newCDPSession(page);
  await session.send("Emulation.setDeviceMetricsOverride", { width: 960, height: 600, deviceScaleFactor: 1.5, mobile: false });
  await expect.poll(() => page.evaluate(() => devicePixelRatio)).toBe(1.5);
  await expect.poll(off).toBeLessThan(1);
});

test("a lost canvas gives way to the version without light, and lights again when it is back", async ({ page }) => {
  await open(page);
  await expect.poll(() => answers(page)).toBeGreaterThan(0);
  await page.evaluate(() => {
    window.lose = document.querySelector<HTMLCanvasElement>("#light")!.getContext("webgl2")!.getExtension("WEBGL_lose_context")!;
    window.lose.loseContext();
  });
  await expect.poll(() => unlit(page)).toBe(true);
  const dark = await answers(page);
  await page.evaluate(() => window.lose.restoreContext());
  await expect.poll(() => unlit(page)).toBe(false);
  await expect.poll(() => answers(page)).toBeGreaterThan(dark);
});

/** How far neighboring beams are from standing a degree apart, at worst; endless before the fan is drawn. */
async function uneven(page: Page, { width, height }: { width: number; height: number }) {
  const segments = (await page.evaluate(() => window.heard.segments)) ?? [];
  const drawn = new Map<number, number>();
  for (let i = 0; i < segments.length; i += 6) {
    const [x0, y0, x1, y1, color] = segments.slice(i, i + 5);
    const [across, down] = [((x0 - x1) / 32768) * width, ((y1 - y0) / 32768) * height];
    // The ends of the spectrum share their colors; every other color belongs to one beam.
    if (color > 45 && color < 285 && Math.hypot(across, down) > 120) drawn.set(color, (Math.atan2(down, across) * 180) / Math.PI);
  }
  const apart = [...drawn].filter(([color]) => drawn.has(color + 1)).map(([color, angle]) => ((drawn.get(color + 1)! - angle + 540) % 360) - 180);
  return apart.length < 150 ? Infinity : Math.max(...apart.map((degrees) => Math.abs(degrees - 1)));
}

for (const viewport of [{ width: 390, height: 844 }, { width: 900, height: 560 }]) {
  test(`the beams of the finale stand a degree apart at ${viewport.width} by ${viewport.height}`, async ({ page }) => {
    await page.setViewportSize(viewport);
    await open(page);
    await expect.poll(() => answers(page)).toBeGreaterThan(0);
    await page.evaluate(() => {
      window.heard.segments = [];
      const finale = document.querySelector<HTMLElement>("#finale")!;
      scrollTo({ top: finale.getBoundingClientRect().top + scrollY + finale.offsetHeight / 2 - innerHeight / 2, behavior: "instant" });
    });
    await expect.poll(() => uneven(page, viewport)).toBeLessThan(0.1);
  });
}
