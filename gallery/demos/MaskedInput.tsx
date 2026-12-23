import { signal, Text, View } from "nsh";
import { MaskedInput } from "ely/shadcn";
import { copy, fill } from "../copy/inputs";
import { Section } from "../section";

/** 0022 MaskedInput: digits fall into the pattern; the slots still empty show in place. */
export function Demo() {
  const done = signal("");
  const complete = ({ value }: { value: string }) => done.set(value);
  return (
    <View class="gap-6 w-80">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <MaskedInput label={copy.masked.date.label} mask={copy.masked.date.mask} hint={copy.masked.date.hint} onComplete={complete} />
          <MaskedInput label={copy.masked.card.label} mask={copy.masked.card.mask} onComplete={complete} />
          <MaskedInput label={copy.masked.phone.label} mask={copy.masked.phone.mask} onComplete={complete} />
          <Text class="font-mono text-xs text-foreground">{fill(copy.masked.done, { value: done() })}</Text>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <MaskedInput label={copy.masked.date.label} mask={copy.masked.date.mask} size="small" />
          <MaskedInput label={copy.masked.date.label} mask={copy.masked.date.mask} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="gap-4">
          <MaskedInput label={copy.masked.date.label} mask={copy.masked.date.mask} value="2026" invalid hint={copy.masked.date.hint} />
          <MaskedInput label={copy.masked.card.label} mask={copy.masked.card.mask} disabled />
        </View>
      </Section>
    </View>
  );
}
