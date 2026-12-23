import { signal, Text, View } from "nsh";
import { InlineEdit } from "ely/shadcn";
import { copy, fill } from "../copy/inputs";
import { Section } from "../section";

/** 0024 InlineEdit: press the text to edit it in place; return saves, escape cancels. */
export function Demo() {
  const saved = signal("");
  const commit = ({ value }: { value: string }) => saved.set(value);
  return (
    <View class="gap-6 w-80">
      <Section title={copy.sections.variants}>
        <View class="gap-3 items-start">
          <InlineEdit value={copy.inline.title.value} label={copy.inline.title.label} placeholder={copy.inline.title.placeholder} variant="title" onCommit={commit} />
          <InlineEdit value={copy.inline.name.value} label={copy.inline.name.label} onCommit={commit} />
          <Text class="font-mono text-xs text-foreground">{fill(copy.inline.saved, { value: saved() })}</Text>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <InlineEdit value={copy.inline.name.value} label={copy.inline.name.label} disabled />
      </Section>
    </View>
  );
}
