import { cleanup, signal, View } from "nsh";
import { SegmentDisplay } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const s = copy.segdisplay;
const UNITS = s.units.split(" | ");

/** 0317 SegmentDisplay: segments draw over their ghosts; a changed digit flashes its cell. */
export function Demo() {
  const level = signal(Math.round(Math.random() * 999));
  const timer = setInterval(() => level.set(Math.round(Math.random() * 999)), 1200);
  cleanup(() => clearInterval(timer));
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <SegmentDisplay label={s.label} value={s.digits_demo} unit={UNITS[0]} />
          <SegmentDisplay label={s.label} value={String(level())} unit={UNITS[2]} places={4} variant="lcd" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <SegmentDisplay label={s.label} value={s.digits_demo} unit={UNITS[0]} size="small" />
          <SegmentDisplay label={s.label} value={s.digits_demo} unit={UNITS[0]} size="large" />
        </View>
      </Section>
    </View>
  );
}
