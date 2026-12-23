import { View } from "nsh";
import { TypingIndicator } from "ely/shadcn";
import { copy } from "../copy/communication";
import { Section } from "../section";

const t = copy.typing;
const LABELS = [t.one, t.two, t.many];
const NAMES = ["Jonas Lind", "Devon Chen", "Mira Tanaka", "Ravi Patel"];

/** 0273 TypingIndicator: one, two or many who write, beside a thread or on a line under a field. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <TypingIndicator names={NAMES.slice(0, 1)} labels={LABELS} />
          <TypingIndicator names={NAMES.slice(0, 2)} labels={LABELS} />
          <TypingIndicator names={NAMES} labels={LABELS} variant="inline" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <TypingIndicator names={NAMES.slice(0, 1)} labels={LABELS} size="small" />
          <TypingIndicator names={NAMES.slice(0, 1)} labels={LABELS} />
          <TypingIndicator names={NAMES.slice(0, 1)} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
