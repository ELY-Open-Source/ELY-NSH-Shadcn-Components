import { View } from "nsh";
import { PageIndicatorLeds } from "ely/shadcn";
import { copy } from "../copy/panels";
import { Section } from "../section";

const s = copy.pageleds;
const LABELS = [s.page_a11y, s.prev_a11y, s.next_a11y];

/** 0359 PageIndicatorLeds: a page change chases through the LEDs; the edge LED blinks toward hidden pages. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <PageIndicatorLeds label={s.label} total={6} value={1} labels={LABELS} />
          <PageIndicatorLeds label={s.label} total={16} value={5} labels={LABELS} variant="accent" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <PageIndicatorLeds label={s.label} total={4} labels={LABELS} size="small" />
          <PageIndicatorLeds label={s.label} total={8} value={7} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
