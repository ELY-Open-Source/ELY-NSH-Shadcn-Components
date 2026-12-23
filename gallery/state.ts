import { setColorScheme, signal, Storage, UrlScheme, type JSX } from "nsh";
import { Themes } from "ely/shadcn";
import { pages, type Page } from "./pages";

export type Scheme = "light" | "dark";

/** What the address or an embedding page asks for: a component alone (`bare`), which, in which theme and on which side. */
export type Stage = { bare?: boolean; page?: string; theme?: string; scheme?: Scheme };

export const themes = Themes.list();
const THEME = "theme";
const SCHEME = "scheme";

/** The component shown. */
export const page = signal<Page>(pages[0]);
/** Its demo, once loaded. */
export const demo = signal<{ Demo: () => JSX.Element } | null>(null);
/** The id of the theme worn. */
export const theme = signal(themes[0].id);

const known = (id: string | null) => themes.find((entry) => entry.id === id)?.id;
const side = (scheme: string | null): Scheme | undefined => (scheme === "light" || scheme === "dark" ? scheme : undefined);

/** What the address asks for: `?bare&theme=blue&scheme=dark#0113`. */
export function address(): Stage {
  const url = UrlScheme.url();
  if (url === null) return {};
  const { hash, searchParams } = new URL(url);
  return { bare: searchParams.has("bare"), page: hash.slice(1), theme: known(searchParams.get("theme")), scheme: side(searchParams.get("scheme")) };
}

/** Shows component `number`, the first one when there is none of that number. */
export function show(number?: string) {
  const next = pages.find((entry) => entry.number === number) ?? pages[0];
  if (demo() && next === page()) return;
  page.set(next);
  demo.set(null);
  next.load().then((loaded) => {
    if (page() === next) demo.set(loaded);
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
