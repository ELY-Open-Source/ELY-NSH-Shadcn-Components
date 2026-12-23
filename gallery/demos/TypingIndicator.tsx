import { View } from "nsh";
import { TypingIndicator } from "ely/shadcn";
import { copy } from "../copy/communication";
import { Section } from "../section";

const t = copy.typing;
const LABELS = [t.one, t.two, t.many];
const NAMES = copy.chat.authors.split(" | ");

/** 0273 TypingIndicator: the dots lift in turn; the bar look runs a vermilion segment along its rule. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <TypingIndicator names={NAMES.slice(0, 1)} labels={LABELS} />
          <TypingIndicator names={NAMES.slice(0, 2)} labels={LABELS} variant="bar" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <TypingIndicator names={NAMES.slice(0, 4)} labels={LABELS} size="small" />
          <TypingIndicator names={NAMES.slice(0, 1)} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
