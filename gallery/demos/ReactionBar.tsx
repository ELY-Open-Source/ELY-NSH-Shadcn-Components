import { View } from "nsh";
import { ReactionBar } from "ely/shadcn";
import { copy } from "../copy/communication";
import { Section } from "../section";

const r = copy.reactions;
const LABELS = [r.add_a11y, r.reaction_a11y, r.you_a11y];
const EMOJIS = ["\u{1F44D}", "\u{1F525}", "\u{2705}", "\u{1F3A7}"];
const COUNTS = [4, 2, 7, 1];

/** 0275 ReactionBar: a press bumps the emoji and rolls its count; your own reactions are framed in vermilion. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <ReactionBar label={r.label} emojis={EMOJIS} counts={COUNTS} mine={[2]} labels={LABELS} />
          <ReactionBar label={r.label} emojis={EMOJIS} counts={COUNTS} mine={[0]} labels={LABELS} variant="strip" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <ReactionBar label={r.label} emojis={EMOJIS} counts={COUNTS} labels={LABELS} size="small" />
          <ReactionBar label={r.label} emojis={EMOJIS} counts={COUNTS} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
