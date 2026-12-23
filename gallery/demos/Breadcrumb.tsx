import { signal, View } from "nsh";
import { Breadcrumb } from "ely/shadcn";
import { copy } from "../copy/links";
import { Section } from "../section";

const PATH = copy.crumbs.items.split(" | ");
const WORDS = { label: copy.crumbs.label, expand: copy.crumbs.expand };

/** 0111 Breadcrumb: the path to a page; a press on a level goes up to it. */
export function Demo() {
  const at = signal(PATH.length - 1);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <Breadcrumb {...WORDS} items={PATH.slice(0, at() + 1)} onNavigate={({ index }) => at.set(index)} />
          <Breadcrumb {...WORDS} items={PATH} variant="slash" />
        </View>
      </Section>
      <Section title={copy.crumbs.narrow}>
        <View class="w-full max-w-sm rounded-lg border border-border px-4 py-2">
          <Breadcrumb {...WORDS} items={PATH} />
        </View>
      </Section>
    </View>
  );
}
