import { View } from "nsh";
import { FindReplace } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const f = copy.findreplace;
const LABELS = [f.find_placeholder, f.replace_placeholder, f.count, f.none, f.prev_a11y, f.next_a11y, f.replace, f.replace_all, f.case_a11y, f.word_a11y, f.regex_a11y, f.close_a11y];

/** 0264 FindReplace: the count flips as the current match moves; the find box shakes when nothing matches. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <FindReplace label={f.label} value={copy.terminal.sample} labels={LABELS} />
          <FindReplace label={f.label} value={copy.terminal.sample} labels={LABELS} variant="replace" />
        </View>
      </Section>
    </View>
  );
}
