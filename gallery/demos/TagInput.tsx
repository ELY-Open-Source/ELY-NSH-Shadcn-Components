import { signal, Text, View } from "nsh";
import { TagInput } from "ely/shadcn";
import { copy, fill } from "../copy/inputs";
import { Section } from "../section";

const INITIAL = copy.tag.initial.split(" | ");

/** 0025 TagInput: add tags with the dashed key, remove them with their ×. */
export function Demo() {
  const count = signal(INITIAL.length);
  return (
    <View class="gap-6 w-80">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <TagInput
            label={copy.tag.label}
            tags={INITIAL}
            add={copy.tag.add}
            placeholder={copy.tag.placeholder}
            remove={copy.tag.remove}
            onAdd={() => count.set(count() + 1)}
            onRemove={() => count.set(count() - 1)}
          />
          <Text class="font-mono text-xs text-foreground">{fill(copy.tag.count, { n: count() })}</Text>
          <TagInput label={copy.tag.label} tags={INITIAL} add={copy.tag.add} remove={copy.tag.remove} variant="ink" />
          <TagInput label={copy.tag.label} tags={INITIAL} add={copy.tag.add} remove={copy.tag.remove} variant="accent" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <TagInput label={copy.tag.label} tags={INITIAL} add={copy.tag.add} remove={copy.tag.remove} size="small" />
          <TagInput label={copy.tag.label} tags={INITIAL} add={copy.tag.add} remove={copy.tag.remove} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <TagInput label={copy.tag.label} tags={INITIAL} add={copy.tag.add} remove={copy.tag.remove} disabled />
      </Section>
    </View>
  );
}
