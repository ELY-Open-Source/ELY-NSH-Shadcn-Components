import { View } from "nsh";
import { InlineEdit } from "ely/shadcn";
import { copy } from "../copy/inputs";
import { Section } from "../section";

/** 0024 InlineEdit: a press edits the text in its place; Return saves, Escape cancels. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-sm rounded-xl border border-border p-6">
          <InlineEdit value="acme-web" label={copy.inline.title.label} placeholder={copy.inline.title.placeholder} variant="title" />
          <InlineEdit value={copy.inline.description.value} label={copy.inline.description.label} placeholder={copy.inline.description.placeholder} />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="gap-2">
          <InlineEdit label={copy.inline.description.label} placeholder={copy.inline.description.placeholder} />
          <InlineEdit value={copy.inline.description.value} label={copy.inline.description.label} disabled />
        </View>
      </Section>
    </View>
  );
}
