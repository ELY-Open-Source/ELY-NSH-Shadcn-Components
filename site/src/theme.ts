/** A theme file of the library. */
interface Theme {
  cssVars: Record<Scheme, Record<string, string | object>>;
}

export type Scheme = "light" | "dark";

const files = import.meta.glob<Theme>("../../crates/ely-shadcn/themes/*.json", { eager: true, import: "default" });
const themes = new Map(Object.entries(files).map(([path, theme]) => [path.slice(path.lastIndexOf("/") + 1, -5), theme]));

const root = document.documentElement;
const watchers = new Set<(theme: string, scheme: Scheme) => void>();

/** The theme worn. */
export let theme = "neutral";
/** The side shown. */
export let scheme = root.dataset.scheme as Scheme;

/** Runs `watch` now and whenever the theme or the side changes. */
export function onTheme(watch: (theme: string, scheme: Scheme) => void) {
  watchers.add(watch);
  watch(theme, scheme);
}

function wear() {
  const roles = themes.get(theme)!.cssVars[scheme];
  root.dataset.scheme = scheme;
  for (const [name, value] of Object.entries(roles)) if (typeof value === "string") root.style.setProperty(`--${name}`, value);
  for (const watch of watchers) watch(theme, scheme);
}

/** Wears theme `id`. */
export function setTheme(id: string) {
  if (!themes.has(id)) throw new Error(`no theme ${id}`);
  if (id === theme) return;
  theme = id;
  wear();
}

/** Shows the other side from now on. */
export function toggleScheme() {
  scheme = scheme === "dark" ? "light" : "dark";
  localStorage.setItem("scheme", scheme);
  wear();
}

/** A color of the theme worn, as linear red, green and blue. */
export function linear(name: string): [number, number, number] {
  const hex = getComputedStyle(root).getPropertyValue(`--${name}`).trim();
  const part = (at: number) => {
    const share = parseInt(hex.slice(at, at + 2), 16) / 255;
    return share <= 0.04045 ? share / 12.92 : ((share + 0.055) / 1.055) ** 2.4;
  };
  return [part(1), part(3), part(5)];
}

/** The color theme `id` gives `role` on the side shown. */
export const colorOf = (id: string, role: string) => themes.get(id)!.cssVars[scheme][role] as string;

/** The ids of the themes around the color wheel: the default, the others without a color of their own, then by hue. */
export const around = [...themes.keys()].sort((a, b) => place(a) - place(b));

function place(id: string) {
  const [red, green, blue] = [1, 3, 5].map((at) => parseInt((themes.get(id)!.cssVars.light.primary as string).slice(at, at + 2), 16));
  const [most, least] = [Math.max(red, green, blue), Math.min(red, green, blue)];
  if (most - least < 24) return id === "neutral" ? -2 : -1;
  const hue = most === red ? (green - blue) / (most - least) : most === green ? 2 + (blue - red) / (most - least) : 4 + (red - green) / (most - least);
  return (hue + 6) % 6;
}
