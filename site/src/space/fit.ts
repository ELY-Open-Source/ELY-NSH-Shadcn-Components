/** The points an app has on a plate, before it asks for more. */
export const WIDE = 640;
export const TALL = 360;

/** How many times the points of a plate `stage` needs to show whole, up to where it would be too small to read. It runs in pages of its own too, so it uses nothing from here. */
export const need = (stage: HTMLElement, wide: number, tall: number) => Math.min(1.7, Math.max(1, stage.scrollWidth / wide, stage.scrollHeight / tall));
