import { View } from "nsh";
import { DiffViewer } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const BEFORE = copy.diff.before.split(" | ");
const AFTER = copy.diff.after.split(" | ");

/** 0159 DiffViewer: removed lines strike through, added ones carry a vermilion edge; the switch flips the layout. */
export function Demo() {
  const diff = (variant?: "unified") => (
    <DiffViewer label={copy.diff.label} titles={[copy.diff.before_title, copy.diff.after_title]} before={BEFORE} after={AFTER} counts={[copy.diff.added, copy.diff.removed]} modes={[copy.diff.split, copy.diff.unified]} variant={variant} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {diff()}
          {diff("unified")}
        </View>
      </Section>
    </View>
  );
}
