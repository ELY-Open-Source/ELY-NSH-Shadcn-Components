import { View } from "nsh";
import { SwipeActions } from "ely/shadcn";
import { copy } from "../copy/mobile";
import { Section } from "../section";

const s = copy.swipe;
const LABELS = [s.leading, ...s.trailing.split(" | "), s.removed, s.undo];

/** 0294 SwipeActions: a row slides to bare its keys and rests open; a long drag left deletes it and the note offers undo. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <SwipeActions label={s.label} titles={s.titles.split(" | ")} details={s.details.split(" | ")} labels={LABELS} />
          <SwipeActions label={s.label} titles={s.titles.split(" | ")} details={s.details.split(" | ")} labels={LABELS} variant="plates" />
        </View>
      </Section>
    </View>
  );
}
