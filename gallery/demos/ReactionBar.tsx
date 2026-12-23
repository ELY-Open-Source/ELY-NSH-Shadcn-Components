import { signal, View } from "nsh";
import { ReactionBar } from "ely/shadcn";
import { copy } from "../copy/communication";
import { Section } from "../section";

const r = copy.reactions;
const LABELS = [r.add_a11y, r.reaction_a11y, r.you_a11y];
const EMOJIS = ["\u{1F44D}", "\u{1F525}", "\u{2705}", "\u{1F389}"];
const COUNTS = [4, 2, 7, 1];

/** 0275 ReactionBar: press one to add yours or take it back. */
export function Demo() {
  const more = signal(2);
  const add = () => more.set(more() === EMOJIS.length ? 2 : more() + 1);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <ReactionBar label={r.label} emojis={EMOJIS} counts={COUNTS} mine={[2]} labels={["", r.reaction_a11y, r.you_a11y]} />
          <ReactionBar label={r.label} emojis={EMOJIS.slice(0, more())} counts={COUNTS} mine={[0]} labels={LABELS} variant="quiet" onAdd={add} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <ReactionBar label={r.label} emojis={EMOJIS} counts={COUNTS} mine={[0]} labels={["", r.reaction_a11y, r.you_a11y]} size="small" />
          <ReactionBar label={r.label} emojis={EMOJIS} counts={COUNTS} mine={[0]} labels={["", r.reaction_a11y, r.you_a11y]} />
          <ReactionBar label={r.label} emojis={EMOJIS} counts={COUNTS} mine={[0]} labels={["", r.reaction_a11y, r.you_a11y]} size="large" />
        </View>
      </Section>
    </View>
  );
}
