import { expect, type Page, test } from "@playwright/test";
import { shell } from "../../gallery/copy/shell.ts";
import components from "../../manifest.json" with { type: "json" };

declare global {
  interface Window {
    /** The components and stages the gallery said it shows, in order. */
    shown: string[];
  }
}
/** Where an embedding page asks the gallery for something. */
interface Stage {
  set(change: object): void;
}

/** Opens the gallery at `address`, writes down what it shows, and answers with the errors it runs into. */
async function open(page: Page, address: string) {
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("console", (message) => message.type() === "error" && errors.push(message.text()));
  await page.addInitScript(() => {
    window.shown = [];
    addEventListener("report", (event) => {
      const { shown } = (event as CustomEvent<{ shown?: string }>).detail;
      if (shown) window.shown.push(shown);
    });
  });
  await page.goto(`/gallery/${address}`);
  return errors;
}

const last = (page: Page) => page.evaluate(() => window.shown.at(-1));

test("every component opens, with something to see and without an error", async ({ page }) => {
  test.setTimeout(900_000);
  const errors = await open(page, `#${components[0].number}`);
  const broken: string[] = [];
  for (const { number, name } of components) {
    await page.evaluate((number) => (location.hash = number), number);
    await expect.poll(() => last(page), { message: `${number} ${name}`, intervals: [20, 50, 100] }).toBe(number);
    const demo = await page.getByTestId("demo").boundingBox();
    if (errors.length > 0 || !demo || demo.height < 8) broken.push(`${number} ${name}: ${errors.splice(0).join(" | ").slice(0, 300) || `a demo of ${demo?.height} points`}`);
  }
  expect(broken).toEqual([]);
});

test("the emoji picker has its emoji", async ({ page }) => {
  const picker = components.find(({ name }) => name === "EmojiPicker")!;
  await open(page, `#${picker.number}`);
  await expect.poll(() => page.getByTestId("demo").getByRole("option").count()).toBeGreaterThan(100);
});

test("a component shows its code and its props", async ({ page }) => {
  const errors = await open(page, "#0001");
  await expect(page.getByRole("heading", { name: components[0].name, exact: true }).first()).toBeVisible();
  await page.getByRole("tab", { name: shell.code }).click();
  await expect(page.getByText('from "ely/shadcn"').first()).toBeVisible();
  await page.getByRole("tab", { name: shell.props }).click();
  await expect(page.getByRole("table", { name: shell.props })).toContainText("label");
  expect(errors).toEqual([]);
});

test("a document that did not load is asked for again", async ({ page }) => {
  await page.route(/reference.*\.json/, (route) => route.abort());
  await open(page, "#0001");
  await page.getByRole("tab", { name: shell.code }).click();
  await expect(page.getByText(shell.failed)).toBeVisible();
  await page.unroute(/reference.*\.json/);
  await page.getByRole("button", { name: shell.retry }).click();
  await expect(page.getByText('from "ely/shadcn"').first()).toBeVisible();
});

test("what an embedding page asks for while the gallery starts is not undone", async ({ page }) => {
  // Asks as soon as there is someone to ask, and again before the app has read the first request.
  await page.addInitScript(() => {
    let stage: Stage;
    Object.defineProperty(window, "stage", {
      get: () => stage,
      set(given: Stage) {
        stage = given;
        stage.set({ page: "0041" });
        queueMicrotask(() => stage.set({ page: "0058" }));
        setTimeout(() => stage.set({ page: "0112" }), 0);
      },
    });
  });
  await open(page, "?bare#0001");
  await expect.poll(() => last(page)).toBe("0112");
  await page.waitForTimeout(1500);
  expect(await last(page)).toBe("0112");
});
