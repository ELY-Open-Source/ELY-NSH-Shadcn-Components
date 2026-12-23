import { List, mount, Scroll, signal, Text, untracked, UrlScheme, View, type JSX } from "nsh";
import { pages } from "./gallery/pages";

/** The page the address names (`#0301`), or the first. */
function linked(): number {
  const number = UrlScheme.url()?.match(/#(\d{4})$/)?.[1];
  return Math.max(0, pages.findIndex((page) => page.number === number));
}

function App() {
  const selected = signal(linked());
  const demo = signal<{ Demo: () => JSX.Element } | null>(null);
  const open = (i: number) => {
    selected.set(i);
    demo.set(null);
    pages[i].load().then((loaded) => {
      if (selected() === i) demo.set(loaded);
    });
  };
  open(untracked(selected));
  UrlScheme.on("change", () => open(linked()));
  return (
    <View testID="gallery" class="flex-1 flex-row bg-background">
      <List each={pages} keyExtractor={(page) => page.number} class="w-56 border-r border-border">
        {(page, i) => (
          <View role="button" class="h-8 justify-center px-4" onPress={() => open(i())}>
            <Text class="text-sm text-foreground">{`${page().number} ${page().name}`}</Text>
          </View>
        )}
      </List>
      <Scroll class="flex-1">
        <View class="gap-4 p-6">
          <Text class="text-lg text-foreground">{pages[selected()].name}</Text>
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
