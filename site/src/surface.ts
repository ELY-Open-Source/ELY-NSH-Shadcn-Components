import { onTheme, scheme, theme } from "./theme.ts";

/** What a surface can be asked to show. */
interface Asked {
  page?: string;
  theme?: string;
  scheme?: string;
}

interface StageWindow extends Window {
  stage?: { set(asked: Asked): void };
}

/** A rounded box in the view. */
export interface Box {
  left: number;
  top: number;
  width: number;
  height: number;
  radius: number;
}

/** Takes what the app reports. */
export type Heard = (detail: Record<string, unknown>) => void;

/** The controls that stand in the light. */
const GLASS = "[role=button],[role=slider],[role=switch],[role=checkbox],[role=radiogroup],[role=radio],[role=tab],[role=combobox],[role=textbox],input";

/** A scroll view around `target` that still has room in the direction of the wheel. */
function takes(target: EventTarget | null, { deltaY }: WheelEvent) {
  for (let at = target as Element | null; at; at = at.parentElement) {
    const room = at.scrollHeight - at.clientHeight;
    if (room > 1 && /auto|scroll/.test(getComputedStyle(at).overflowY) && (deltaY < 0 ? at.scrollTop > 0 : at.scrollTop < room - 1)) return true;
  }
  return false;
}

/** A live part of the library in the page: its app, running as WebAssembly, showing one thing alone. */
export class Surface {
  readonly frame = document.createElement("iframe");
  /** Whether what it shows is on screen. */
  shown = false;
  private asked: Asked;

  /** Shows `page` in `place`: a component whole, or only the first part of its demo as a `specimen`. */
  constructor(place: HTMLElement, page: string, title: string, heard?: Heard, form = "clear") {
    this.asked = { page, theme, scheme };
    this.frame.title = title;
    this.frame.src = `/gallery/?bare&clear&${form}&theme=${theme}&scheme=${scheme}#${page}`;
    this.frame.addEventListener("load", () => this.settle(heard));
    place.append(this.frame);
    onTheme((theme, scheme) => this.set({ theme, scheme }));
  }

  /** Shows something else, or the same in other colors. */
  set(asked: Asked) {
    const news = Object.entries(asked).filter(([key, value]) => this.asked[key as keyof Asked] !== value);
    if (news.length === 0) return;
    Object.assign(this.asked, asked);
    this.window.stage?.set(Object.fromEntries(news));
  }

  /** The boxes of its controls, where they are in the view now. */
  boxes(): Box[] {
    const inside = this.shown && this.frame.contentDocument;
    if (!inside) return [];
    const { left, top } = this.frame.getBoundingClientRect();
    return [...inside.querySelectorAll<HTMLElement>(GLASS)].flatMap((control) => {
      const box = control.getBoundingClientRect();
      if (box.width < 4 || box.height < 4) return [];
      return [{ left: left + box.left, top: top + box.top, width: box.width, height: box.height, radius: parseFloat(getComputedStyle(control).borderTopLeftRadius) || 0 }];
    });
  }

  private get window() {
    return this.frame.contentWindow as StageWindow;
  }

  /** Makes the loaded app part of the page: no ground of its own, the page's wheel and pointer. */
  private async settle(heard?: Heard) {
    const { window: inner, frame } = this;
    const inside = inner.document;
    const style = inside.createElement("style");
    // A canvas in a scroll view is left out of pictures of the page unless it is a layer of its own.
    style.textContent = "html,body{background:transparent!important}canvas{transform:translateZ(0)}";
    inside.head.append(style);
    inner.addEventListener("report", (event) => heard?.((event as CustomEvent<Record<string, unknown>>).detail));
    inner.addEventListener(
      "wheel",
      (event) => {
        if (event.ctrlKey || takes(event.target, event)) return;
        event.preventDefault();
        const { deltaX, deltaY, deltaMode } = event;
        frame.dispatchEvent(new WheelEvent("wheel", { deltaX, deltaY, deltaMode, bubbles: true, cancelable: true }));
      },
      { passive: false },
    );
    inner.addEventListener("pointermove", ({ clientX, clientY, pointerType }) => {
      const { left, top } = frame.getBoundingClientRect();
      frame.dispatchEvent(new PointerEvent("pointermove", { clientX: clientX + left, clientY: clientY + top, pointerType, bubbles: true }));
    });
    while (!inside.querySelector("[data-testid=stage]")) await new Promise(requestAnimationFrame);
    // What was asked for while the app started.
    inner.stage?.set(this.asked);
    this.shown = true;
    frame.dataset.shown = "";
  }
}

/** Runs `start` once `element` is a screen away from being seen. */
export function near(element: Element, start: () => void) {
  const watch = new IntersectionObserver(
    ([{ isIntersecting }]) => {
      if (!isIntersecting) return;
      watch.disconnect();
      start();
    },
    { rootMargin: "100% 0px" },
  );
  watch.observe(element);
}
