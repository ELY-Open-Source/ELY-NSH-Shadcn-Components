import { View } from "nsh";
import { LcdReadout } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const l = copy.lcd;
const LINES = l.lines.split(" | ").flatMap((page) => page.split(" / "));

/** 0319 LcdReadout: press it for the next page of two lines; the button beside it switches the backlight. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <LcdReadout label={l.label} lines={LINES} labels={[l.backlight_a11y]} />
          <LcdReadout label={l.label} lines={LINES} labels={[l.backlight_a11y]} value={1} variant="filled" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <LcdReadout label={l.label} lines={LINES} labels={[l.backlight_a11y]} value={2} size="small" />
          <LcdReadout label={l.label} lines={LINES} labels={[l.backlight_a11y]} value={2} size="large" />
        </View>
      </Section>
    </View>
  );
}
