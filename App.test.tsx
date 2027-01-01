import { describe, expect, open, test, type OpenOptions } from "nsh/test";

const SEARCH = "label:Search components...";

/** The gallery in a desktop browser, at component `page`. */
const at = (page: string, options: OpenOptions = {}): OpenOptions => ({ width: 1280, height: 800, platform: "web", host: host({ page }), ...options });

/** The page around the gallery, asking for `asked` and hearing into `heard`. */
const host = (asked: object, heard: unknown[] = []) => ({ handlers: { stage: () => asked, home: () => null, report: (detail: unknown) => void heard.push(detail) } });

describe("the list", () => {
  test("opens at the component of the address and marks it", async () => {
    const app = await open("./App.tsx", at("0113"));
    expect(app.accessibility("id:components >> label:Tab")?.current).toBe("page");
    expect(app.shows("id:components >> label:Button")).toBe(false);
  });

  test("finds a component by its name, number, Chinese name and group", async () => {
    const app = await open("./App.tsx", at("0001"));
    for (const [query, name] of [["date p", "DatePicker"], ["0204", "MonthPicker"], ["开关", "Switch"], ["signal", "Goniometer"]]) {
      await app.clear(SEARCH);
      await app.type(SEARCH, query);
      await app.waitFor(`id:components >> label:${name}`);
    }
    await app.clear(SEARCH);
    await app.type(SEARCH, "zzz");
    await app.waitFor("No components found.");
  });

  test("shows the component chosen", async () => {
    const app = await open("./App.tsx", at("0001"));
    await app.press("id:components >> label:IconButton");
    await app.waitFor("Buttons · 0002");
    expect(app.accessibility("id:components >> label:IconButton")?.current).toBe("page");
  });

  test("follows the component when it changes elsewhere", async () => {
    const app = await open("./App.tsx", at("0040"));
    for (const name of ["Checkbox", "CheckboxGroup", "Switch"]) {
      await app.press(`id:page >> text:${name}`);
      await app.waitFor(`id:components >> label:${name}`);
    }
    expect(app.accessibility("id:components >> label:Switch")?.current).toBe("page");
  });
});

describe("a page", () => {
  test("shows the demo, then the code and the props", async () => {
    const app = await open("./App.tsx", at("0113"));
    await app.waitFor("id:demo >> label:Overview >> nth=0");
    await app.press("role:tab[Code]");
    await app.waitFor('text:/^import .* from "nsh";/');
    expect(app.shows('text:/import \\{ Tab \\} from "ely\\/shadcn"/')).toBe(true);
    await app.press("role:tab[Props]");
    await app.waitFor("selected");
    expect(app.shows('"default" | "line"')).toBe(true);
    expect(app.shows("Required")).toBe(true);
  });

  test("of an alias names its component and leads to it", async () => {
    const app = await open("./App.tsx", at("0006"));
    await app.press("role:tab[Props]");
    await app.waitFor("id:page >> text:label");
    expect(app.shows("id:page >> text:variant")).toBe(false);
    await app.press("Alias of Button with the link variant.");
    await app.waitFor("Buttons · 0001");
  });
});

describe("a demo", () => {
  test("adds the next task to the column asked", async () => {
    const app = await open("./App.tsx", at("0153"));
    const added = "id:demo >> text:Upgrade build workers to Node.js 22 >> nth=1";
    await app.waitFor("id:demo >> text:Add task >> nth=0");
    expect(app.shows(added)).toBe(false);
    await app.press("id:demo >> text:Add task >> nth=0");
    await app.waitFor(added);
  });

  test("loads the rest of the feed and takes its button away", async () => {
    const app = await open("./App.tsx", at("0152"));
    await app.press("id:demo >> text:Load more");
    await app.waitFor("id:demo >> text:Tomás Ruiz >> nth=2");
    expect(app.shows("id:demo >> text:Load more")).toBe(false);
  });
});

describe("the looks", () => {
  test("a theme is kept, and leaves the page as it was", async () => {
    const app = await open("./App.tsx", at("0113"));
    await app.press("role:tab[Props]");
    await app.press("id:themes >> role:combobox");
    await app.press("Blue");
    await app.waitUntil(() => app.storage().theme === "blue");
    expect(app.accessibility("role:tab[Props]")?.selected).toBe(true);
  });

  test("the side is kept", async () => {
    const app = await open("./App.tsx", at("0001"));
    await app.press("label:Toggle appearance");
    expect(app.storage().scheme).toBe("dark");
  });

  test("a theme and a side kept come back", async () => {
    const app = await open("./App.tsx", at("0001", { storage: { theme: "rose", scheme: "dark" } }));
    expect(app.accessibility("id:themes >> role:combobox")).toMatchObject({ label: "Select theme" });
    await app.press("label:Toggle appearance");
    expect(app.storage()).toMatchObject({ theme: "rose", scheme: "light" });
  });
});

test("on a phone the list is behind a button and closes on a choice", async () => {
  const app = await open("./App.tsx", { host: host({ page: "0001" }) });
  expect(app.shows("id:components")).toBe(false);
  await app.press("label:Open navigation");
  await app.press("id:components >> label:ButtonGroup");
  await app.waitFor("Buttons · 0004");
  await app.waitUntil(() => !app.shows("id:components"));
});

test("the sign-in demo answers its link", async () => {
  const app = await open("./App.tsx", { host: host({ bare: true, page: "0128" }) });
  await app.press("label:Forgot password? >> nth=0");
  await app.waitFor("We sent a password reset link to your email.");
});

test("the small players open the full one, and close until asked back", async () => {
  const app = await open("./App.tsx", { host: host({ bare: true, page: "0233" }) });
  await app.press("label:Open full player >> nth=0");
  await app.waitFor("Ship notes, episode 12");
  await app.press("Show player again");
  await app.waitUntil(() => !app.shows("Ship notes, episode 12"));
  await app.press("label:Close player >> nth=1");
  await app.waitFor("Show player again");
  await app.press("Show player again");
  await app.waitUntil(() => !app.shows("Show player again"));
});

test("alone, a component has nothing around it", async () => {
  const app = await open("./App.tsx", { host: host({ bare: true, page: "0113" }) });
  await app.waitFor("id:stage");
  expect(app.shows("id:gallery")).toBe(false);
});

test("a specimen is the first part of a demo, and the page around hears what shows", async () => {
  const heard: unknown[] = [];
  const app = await open("./App.tsx", { width: 640, height: 360, host: host({ bare: true, clear: true, specimen: true, page: "0043" }, heard) });
  await app.waitFor("Auto-deploy main branch");
  expect(app.shows("Variants")).toBe(false);
  expect(app.shows("Sizes")).toBe(false);
  await app.host.send("stage", { page: "0235" });
  await app.waitFor("role:button");
  expect(heard).toEqual([{ shown: "0043" }, { shown: "0235" }]);
});

// Each is awaited: two sends at once reach the app in either order.
test("a later request of an embedding page wins and keeps the theme", async () => {
  const app = await open("./App.tsx", at("0001"));
  await app.host.send("stage", { theme: "blue", page: "0113" });
  await app.host.send("stage", { page: "0002" });
  await app.waitFor("Buttons · 0002");
  expect(app.shows("Blue")).toBe(true);
});

test("a start that fails still shows the component", async () => {
  const app = await open("./App.tsx", at("0113", { host: host({ page: "0113", theme: "nope" }) }));
  await app.waitFor("Navigation items · 0113");
  expect(app.shows("Neutral")).toBe(true);
});
