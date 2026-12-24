import { host, setColorScheme, signal, Storage, UrlScheme, type JSX } from "nsh";
import { Themes } from "ely/shadcn";
import { pages, type Page } from "./pages";

export type Scheme = "light" | "dark";

/** What the page's address (`href`) or an embedding page asks for: a component alone (`bare`), on no ground of its own (`clear`), only the first part of its demo (`specimen`), which, in which theme and on which side. */
export type Stage = { href?: string; bare?: boolean; clear?: boolean; specimen?: boolean; page?: string; theme?: string; scheme?: Scheme };

/** What the website shows that is not a component of its own, by name. */
const stages: Record<string, Page["load"]> = {
  light: () => import("./stages/light"),
  card: () => import("./stages/card"),
  dashboard: () => import("./stages/dashboard"),
};

export const themes = Themes.list();
const THEME = "theme";
const SCHEME = "scheme";

/** The component shown. */
export const page = signal<Page>(pages[0]);
/** Its demo, once loaded. */
export const demo = signal<{ Demo: () => JSX.Element } | null>(null);
/** Whether a demo shows its first part only, without its title. */
export const specimen = signal(false);
/** The id of the theme worn. */
export const theme = signal(themes[0].id);

const known = (id: string | null) => themes.find((entry) => entry.id === id)?.id;
const side = (scheme: string | null): Scheme | undefined => (scheme === "light" || scheme === "dark" ? scheme : undefined);

/** What the address asks for: `?bare&clear&theme=blue&scheme=dark#0113`. */
export function address(href = UrlScheme.url()): Stage {
  if (href === null) return {};
  const { hash, searchParams } = new URL(href);
  return { bare: searchParams.has("bare"), clear: searchParams.has("clear"), specimen: searchParams.has("specimen"), page: hash.slice(1), theme: known(searchParams.get("theme")), scheme: side(searchParams.get("scheme")) };
}

let shown: Page["load"] | null = null;

/** Shows component `number` or the stage of that name, the first component when there is neither, and tells the page around once it does. */
export function show(number = "") {
  const next = pages.find((entry) => entry.number === number) ?? pages[0];
  const load = stages[number] ?? next.load;
  if (load === shown) return;
  shown = load;
  page.set(next);
  demo.set(null);
  load().then((loaded) => {
    if (shown !== load) return;
    demo.set(loaded);
    if (host.available()) host.post("report", { shown: number });
  });
}

/** Shows component `number` at an address of its own. */
export function open(number: string) {
  show(number);
  const url = UrlScheme.url();
  if (url !== null) UrlScheme.setUrl(`${url.replace(/#.*$/, "")}#${number}`, { history: "push" });
}

/** Wears theme `id`. */
export async function wear(id: string) {
  if (!known(id)) throw new Error(`no theme ${id}`);
  theme.set(id);
  await Themes.set(id);
}

/** Wears theme `id` from now on. */
export async function keepTheme(id: string) {
  await wear(id);
  await Storage.setItem(THEME, id);
}

/** Shows the light or the dark side from now on. */
export async function keepScheme(scheme: Scheme) {
  setColorScheme(scheme);
  await Storage.setItem(SCHEME, scheme);
}

/** Puts back the theme and the side kept. */
export async function restore() {
  const [id, scheme] = [known(await Storage.getItem(THEME)), side(await Storage.getItem(SCHEME))];
  if (scheme) setColorScheme(scheme);
  if (id) await wear(id);
}
