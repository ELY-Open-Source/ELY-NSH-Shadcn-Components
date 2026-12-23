import { signal, Text, View } from "nsh";
import { Breadcrumb } from "ely/shadcn";
import { copy } from "../copy/links";
import { Section } from "../section";

const PATH = copy.crumbs.items.split(" | ");

/** 0111 Breadcrumb: crumbs fade in along the path; the narrow trail folds its middle behind the key. */
export function Demo() {
  const went = signal(PATH.length - 1);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <Breadcrumb items={PATH.slice(0, went() + 1)} label={copy.crumbs.label} expand={copy.crumbs.expand} onNavigate={({ index }) => went.set(index)} />
          <Breadcrumb items={PATH} label={copy.crumbs.label} expand={copy.crumbs.expand} variant="arrow" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-72 border border-border p-3">
          <Breadcrumb items={PATH} label={copy.crumbs.label} expand={copy.crumbs.expand} />
        </View>
      </Section>
      <Text class="font-mono text-xs text-muted-foreground">{PATH[went()]}</Text>
    </View>
  );
}
