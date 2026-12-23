import { host, mount, Scroll, setColorScheme, signal, UrlScheme, View } from "nsh";
import { Drawer } from "ely/shadcn";
import { shell } from "./gallery/copy/shell";
import { ComponentPage, Shown } from "./gallery/page";
import { Bar, Components } from "./gallery/shell";
import { address, restore, show, specimen, wear, type Stage } from "./gallery/state";

/** The gallery: the bar, the components and the page of one. */
function Gallery() {
  const menu = signal(false);
  return (
    <View testID="gallery" class="flex-1 pt-[env(safe-area-inset-top)] pr-[env(safe-area-inset-right)] pb-[env(safe-area-inset-bottom)] pl-[env(safe-area-inset-left)]">
      <Bar onMenu={() => menu.set(true)} />
      <View class="flex-1 flex-row">
        <View class="w-64 border-r border-border max-md:hidden">
          <Components />
        </View>
        <ComponentPage />
      </View>
      <Drawer open={menu()} title={shell.title} close={shell.close} variant="left" onClose={() => menu.set(false)}>
        <Components onOpen={() => menu.set(false)} />
      </Drawer>
    </View>
  );
}

/** A component alone, for a page that embeds it; on that page's own ground (`clear`) it has room for its focus ring only. */
function Alone(props: { clear: boolean }) {
  return (
    <Scroll class="flex-1" contentClass={specimen() ? "grow justify-center" : ""}>
      <View testID="stage" class={specimen() ? "p-8" : props.clear ? "p-1" : "gap-4 p-6"}>
        <Shown />
      </View>
    </Scroll>
  );
}

function App() {
  // Nothing shows until the component, the theme and the side are known.
  const face = signal<"gallery" | "alone" | "clear" | null>(null);
  // All but the theme changes at once, so a request never undoes a later one.
  const apply = async (asked: Stage) => {
    if (asked.page) show(asked.page);
    if (asked.scheme) setColorScheme(asked.scheme);
    if (asked.theme) await wear(asked.theme);
  };
  const start = async () => {
    let asked = address();
    try {
      if (host.available()) {
        const given = await host.call<Stage>("stage");
        asked = { ...address(given.href), ...given };
      }
      specimen.set(asked.specimen === true);
      if (!asked.bare) await restore();
      await apply(asked);
    } finally {
      show(asked.page);
      face.set(!asked.bare ? "gallery" : asked.clear ? "clear" : "alone");
    }
  };
  // Requests and moves of the address wait for the start, which would undo them.
  const ready = start().catch(console.error);
  if (host.available()) host.on<Stage>("stage", (asked) => ready.then(() => apply(asked)));
  UrlScheme.on("change", () => ready.then(() => show(address().page)));
  return (
    <View class={`flex-1 text-foreground ${face() === "clear" ? "" : "bg-background"}`}>
      {(() => {
        const shape = face();
        if (shape === null) return null;
        return shape === "gallery" ? <Gallery /> : <Alone clear={shape === "clear"} />;
      })()}
    </View>
  );
}

mount(App);
