import { createMotion, effect, resource, Scroll, signal, Text, View, type MotionSpec, type ScrollRef } from "nsh";
import { Link as Anchor, Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "nsh/base";
import { Head } from "nsh/web";
import { Button, CodeBlock, Link, Skeleton, Tab } from "ely/shadcn";
import { fill } from "./copy/shared";
import { groups, shell } from "./copy/shell";
import { pages, type Page } from "./pages";
import file from "./reference.json?url";
import { demo, open, page } from "./state";

const REPOSITORY = "https://github.com/ELY-Open-Source/ELY-NSH-Shadcn-Components/blob/main";
const ENTER: MotionSpec = { keyframes: { opacity: [0, 1], translateY: [8, 0] }, duration: 240 };
const TABS = [shell.preview, shell.code, shell.props];
const COLUMNS = ["md:w-36 md:shrink-0", "md:flex-2", "md:w-28 md:shrink-0", "md:flex-3"];

/** A prop: its name, type, default (`null` when it must be given) and meaning. */
type Prop = [name: string, type: string, fallback: string | null, meaning: string];
type Reference = Record<string, { code: string; props: Prop[] }>;

/** The code and props of every component. */
async function load(signal: AbortSignal): Promise<Reference> {
  const answer = await fetch(file, { signal });
  if (!answer.ok) throw new Error(`${answer.status} ${answer.url}`);
  return answer.json();
}

/** The current component's demo, once loaded. */
export function Shown() {
  return (
    <View>
      {(() => {
        const loaded = demo();
        return loaded ? <loaded.Demo /> : null;
      })()}
    </View>
  );
}

function Preview() {
  const entrance = createMotion({ initial: { opacity: 0 } });
  effect(() => {
    if (demo()) entrance.play(ENTER);
  });
  return (
    <View class="min-h-96 rounded-xl border border-border p-6 md:p-10">
      <View testID="demo" style={entrance.style}>
        <Shown />
      </View>
    </View>
  );
}

/** `text`, what stands between backticks in the code face. */
function Prose(props: { of: string }) {
  return (
    <Text class="text-sm text-foreground">
      {props.of.split("`").map((part, i) => (i % 2 ? <Text class="font-mono text-[13px]">{part}</Text> : part))}
    </Text>
  );
}

/** The props as a table; on phones each prop is a block of its own. */
function Props(props: { of: Prop[] }) {
  return (
    <Table accessibilityLabel={shell.props} class="overflow-hidden rounded-xl border border-border">
      <TableHeader class="max-md:hidden">
        <TableRow class="gap-4 border-b border-border bg-muted/50 px-4 py-2">
          {[shell.prop, shell.type, shell.default, shell.description].map((name, i) => (
            <TableHead class={COLUMNS[i]}>
              <Text class="text-xs font-medium text-muted-foreground">{name}</Text>
            </TableHead>
          ))}
        </TableRow>
      </TableHeader>
      <TableBody>
        {props.of.map(([name, type, fallback, meaning]) => (
          <TableRow class="flex-col gap-1 border-b border-border px-4 py-3 last:border-b-0 md:flex-row md:gap-4">
            <TableCell class={COLUMNS[0]}>
              <Text class="font-mono text-sm font-medium text-foreground">{name}</Text>
            </TableCell>
            <TableCell class={COLUMNS[1]}>
              <Text class="font-mono text-xs/5 text-muted-foreground">{type}</Text>
            </TableCell>
            <TableCell class={`flex-row gap-2 ${fallback === "" ? "max-md:hidden" : ""} ${COLUMNS[2]}`}>
              {fallback ? <Text class="text-xs/5 text-muted-foreground md:hidden">{shell.default}</Text> : null}
              <Text class={`text-xs/5 ${fallback === null ? "text-foreground" : "font-mono text-muted-foreground"}`}>{fallback ?? shell.required}</Text>
            </TableCell>
            <TableCell class={COLUMNS[3]}>
              <Prose of={meaning} />
            </TableCell>
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}

/** The component before or after the current one, a link to its page. */
function Neighbor(props: { of: Page | undefined; label: string; end?: boolean }) {
  return (
    <View class="flex-1">
      {props.of ? (
        <Anchor
          href={`#${props.of.number}`}
          openWith="app"
          onOpen={({ href }) => open(href.slice(1))}
          class={`gap-1 rounded-lg border border-border p-4 transition-colors hover:bg-accent focus-visible:ring-[3px] focus-visible:ring-ring/50 ${props.end ? "items-end" : ""}`}
        >
          <Text class="text-xs text-muted-foreground">{props.label}</Text>
          <Text class="text-sm font-medium text-foreground">{props.of.name}</Text>
        </Anchor>
      ) : null}
    </View>
  );
}

/** The page of the current component: what it is, its demo, its code and its props. */
export function ComponentPage() {
  const tab = signal(0);
  const asked = signal(false);
  const reference = resource(asked, (_, { signal }) => load(signal));
  const main = () => page().aliasOf?.name ?? page().name;
  const entry = () => reference()?.[main()];
  const at = () => pages.indexOf(page());
  const choose = (i: number) => {
    if (i > 0) asked.set(true);
    tab.set(i);
  };
  let scroll: ScrollRef | undefined;
  effect(() => {
    page();
    scroll?.scrollTo({ y: 0, animated: false });
  });
  const alias = () => {
    const of = page().aliasOf;
    return of ? <Link text={fill(shell.aliasOf, { name: of.name, variant: of.variant })} onPress={() => open(of.number)} /> : null;
  };
  const panel = () => {
    if (tab() === 0) return <Preview />;
    if (reference.error()) {
      return (
        <View class="items-start gap-3 rounded-xl border border-border p-6">
          <Text class="text-sm font-medium text-foreground">{shell.failed}</Text>
          <Text class="font-mono text-xs text-muted-foreground">{String(reference.error())}</Text>
          <Button label={shell.retry} variant="outline" size="small" onPress={reference.refetch} />
        </View>
      );
    }
    const found = entry();
    if (!found) return <Skeleton label={shell.loading} />;
    if (tab() === 1) return <CodeBlock code={found.code} title={`${main()}.tsx`} copy={shell.copyCode} />;
    // An alias is its component with the variant set.
    const taken = found.props.filter(([name]) => !page().aliasOf || name !== "variant");
    return taken.length ? <Props of={taken} /> : <Text class="text-sm text-muted-foreground">{shell.noProps}</Text>;
  };
  return (
    <Scroll ref={(node) => (scroll = node)} testID="page" class="flex-1" contentClass="items-center">
      <Head title={`${page().name} · ${shell.title}`} description={page().description} />
      <View class="w-full max-w-4xl gap-8 px-4 py-8 md:px-10 md:py-12">
        <View class="items-start gap-2">
          <Text class="text-sm tabular-nums text-muted-foreground">{`${groups[page().group]} · ${page().number}`}</Text>
          <Text role="header" accessibilityLevel={1} class="text-3xl font-semibold tracking-tight text-foreground">
            {page().name}
          </Text>
          <Text class="text-base text-muted-foreground">{page().description}</Text>
          {alias()}
        </View>
        <View class="gap-6">
          <View class="flex-row items-end justify-between border-b border-border">
            <View role="tablist" class="flex-row gap-2">
              {TABS.map((name, i) => (
                <Tab label={name} variant="line" selected={tab() === i} onPress={() => choose(i)} />
              ))}
            </View>
            <Link class="pb-2" text={shell.source} href={`${REPOSITORY}/${page().source}`} variant="external" />
          </View>
          {panel()}
        </View>
        <View class="flex-row gap-4">
          <Neighbor of={pages[at() - 1]} label={shell.previous} />
          <Neighbor of={pages[at() + 1]} label={shell.next} end />
        </View>
      </View>
    </Scroll>
  );
}
