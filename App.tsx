import { host, List, mount, Scroll, setColorScheme, signal, Text, UrlScheme, View, type JSX } from "nsh";
import { Themes } from "ely/shadcn";
import { pages } from "./gallery/pages";

/** What the page asks of the gallery: one component alone (`bare`), which, and in which theme and appearance. */
type Stage = { bare: boolean; page: string; theme: string | null; scheme: "light" | "dark" | null };

function App() {
  const selected = signal(0);
  const bare = signal(false);
  const demo = signal<{ Demo: () => JSX.Element } | null>(null);
  const show = (number: string) => {
    const i = Math.max(0, pages.findIndex((page) => page.number === number));
    if (demo() && i === selected()) return;
    selected.set(i);
    demo.set(null);
    pages[i].load().then((loaded) => {
      if (selected() === i) demo.set(loaded);
    });
  };
  if (host.available()) {
    const apply = (asked: unknown) => {
      const stage = asked as Stage;
      bare.set(stage.bare);
      if (stage.theme) Themes.set(stage.theme);
      if (stage.scheme) setColorScheme(stage.scheme);
      show(stage.page);
    };
    host.call("stage").then(apply);
    host.on("stage", apply);
  } else show("0001");
  UrlScheme.on("change", () => show(UrlScheme.url()?.match(/#(\d{4})$/)?.[1] ?? "0001"));
  return (
    <View testID="gallery" class="flex-1 flex-row bg-background text-foreground">
      {bare() ? null : (
        <List each={pages} keyExtractor={(page) => page.number} class="w-56 border-r border-border">
          {(page) => (
            <View role="button" class="h-8 justify-center px-4" onPress={() => show(page().number)}>
              <Text class="text-sm text-foreground">{`${page().number} ${page().name}`}</Text>
            </View>
          )}
        </List>
      )}
      <Scroll class="flex-1">
        <View testID="stage" class="gap-4 p-6">
          {(() => {
            const loaded = demo();
            return loaded ? <loaded.Demo /> : null;
          })()}
        </View>
      </Scroll>
    </View>
  );
}

mount(App);
