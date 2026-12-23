import { View } from "nsh";
import { ShiftKey } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

const s = copy.shiftkey;
const LABELS = [s.key, s.latched, s.hint];
const SECONDARY = s.secondary.split(" | ");

/** 0316 ShiftKey: hold, or double tap to latch, and the secondary legends light one after another. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <ShiftKey labels={LABELS} secondary={SECONDARY} />
          <ShiftKey labels={LABELS} secondary={SECONDARY} variant="ink" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <ShiftKey labels={LABELS} secondary={SECONDARY} size="small" />
          <ShiftKey labels={LABELS} secondary={SECONDARY} size="large" />
        </View>
      </Section>
    </View>
  );
}
