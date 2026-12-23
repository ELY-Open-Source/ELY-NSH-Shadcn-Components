import { colorScheme, computed, effect, host, List, openUrl, reduceMotion, signal, Text, untracked, View, type ListRef } from "nsh";
import { Link } from "nsh/base";
import { IconButton, NavItem, SearchField, Select } from "ely/shadcn";
import { fill } from "./copy/shared";
import { groups, shell } from "./copy/shell";
import { pages, type Page } from "./pages";
import { keepScheme, keepTheme, open, page, theme, themes } from "./state";

const SITE = "https://elynsh-shadcn.elydora.com/";
const ROW = 32;
// The rows above the current component when the list opens at it.
const LEAD = 6;
const THEMES = themes.map(({ id, name }) => ({ value: id, title: name }));

/** A row of the list: a group's heading or a component. */
type Row = { key: string; heading: string } | { key: string; entry: Page };

const plain = (text: string) => text.toLowerCase().replace(/[\s-]+/g, "");

/** The components whose name, number, Chinese name or group holds `query`, each group under its heading. */
function rows(query: string): Row[] {
  const wanted = plain(query);
  const found = pages.filter((entry) => [entry.name, entry.number, entry.zh, groups[entry.group]].some((text) => plain(text).includes(wanted)));
  return found.flatMap((entry, i): Row[] => {
    const row = { key: entry.number, entry };
    return entry.group === found[i - 1]?.group ? [row] : [{ key: entry.group, heading: groups[entry.group] }, row];
  });
}

/** The components under a search field, open at the current one and following it; `onOpen` follows each choice. */
export function Components(props: { onOpen?: () => void }) {
  const query = signal("");
  const shown = computed(() => rows(query()));
  const headings = computed(() => shown().flatMap((row, i) => ("heading" in row ? [i] : [])));
  const place = (of: Page) => untracked(shown).findIndex((row) => row.key === of.number);
  let list: ListRef | undefined;
  let seen = untracked(page);
  const start = Math.max(0, place(seen) - LEAD);
  effect(() => {
    if (page() === seen) return;
    seen = page();
    const index = place(seen);
    if (index >= 0) list?.scrollToIndex({ index, viewPosition: 0.5, animated: !untracked(reduceMotion) });
  });
  const choose = (entry: Page) => {
    seen = entry;
    open(entry.number);
    props.onOpen?.();
  };
  return (
    <View class="flex-1 gap-1 md:px-3 md:pt-3">
      <SearchField
        label={shell.search}
        placeholder={shell.searchPlaceholder}
        clear={shell.clear}
        onChange={({ value }) => query.set(value)}
        onClear={() => query.set("")}
      />
      <List
        ref={(node) => (list = node)}
        testID="components"
        each={shown()}
        keyExtractor={(row) => row.key}
        estimatedItemSize={ROW}
        initialScrollIndex={start}
        stickyHeaderIndices={headings()}
        accessibilityLabel={shell.components}
        class="flex-1"
        contentClass="pb-6"
        empty={<Text class="px-2 py-6 text-sm text-muted-foreground">{shell.searchEmpty}</Text>}
      >
        {(row) => (
          <View class="bg-background">
            {(() => {
              const current = row();
              if ("entry" in current) return <NavItem label={current.entry.name} current={current.entry === page()} onPress={() => choose(current.entry)} />;
              return (
                <Text role="header" accessibilityLevel={2} class="px-2 pb-1 pt-4 text-xs font-medium text-muted-foreground">
                  {current.heading}
                </Text>
              );
            })()}
          </View>
        )}
      </List>
    </View>
  );
}

/** The bar over every page: the way home, the theme and the side it shows. */
export function Bar(props: { onMenu: () => void }) {
  const dark = () => colorScheme() === "dark";
  return (
    <View class="h-14 flex-row items-center gap-2 border-b border-border px-4">
      <IconButton class="md:hidden" glyph="panelLeft" label={shell.menu} variant="ghost" size="small" onPress={props.onMenu} />
      <Link
        href="/"
        openWith="app"
        accessibilityLabel={`${shell.title}, ${shell.home}`}
        onOpen={() => (host.available() ? host.post("home") : openUrl(SITE))}
        class="justify-center rounded-md px-1 focus-visible:ring-[3px] focus-visible:ring-ring/50 pointer-coarse:min-h-11"
      >
        <Text class="text-sm font-semibold text-foreground">{shell.title}</Text>
      </Link>
      <Text class="text-sm text-muted-foreground max-md:hidden">{fill(shell.count, { n: pages.length })}</Text>
      <View class="flex-1" />
      <Select testID="themes" class="w-32" label={shell.theme} items={THEMES} value={theme()} variant="ghost" size="small" onChange={({ value }) => keepTheme(value)} />
      <IconButton glyph={dark() ? "sun" : "moon"} label={shell.appearance} variant="ghost" size="small" onPress={() => keepScheme(dark() ? "light" : "dark")} />
    </View>
  );
}
