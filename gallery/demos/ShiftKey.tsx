import { View } from "nsh";
import { ShiftKey } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const s = copy.shiftkey;
const LABELS = [s.key, s.latched, s.hint];
const FUNCTIONS = s.secondary.split(" | ");

/** 0316 ShiftKey: hold it for the second functions, or double-press it to keep them on. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-8">
          <ShiftKey labels={LABELS} secondary={FUNCTIONS} />
          <ShiftKey labels={LABELS} secondary={FUNCTIONS} variant="secondary" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <ShiftKey labels={[s.key, s.latched]} secondary={FUNCTIONS} size="small" />
          <ShiftKey labels={[s.key, s.latched]} secondary={FUNCTIONS} />
          <ShiftKey labels={[s.key, s.latched]} secondary={FUNCTIONS} size="large" />
        </View>
      </Section>
    </View>
  );
}
