import { signal, View } from "nsh";
import { OnboardingPager } from "ely/shadcn";
import { copy } from "../copy/mobile";
import { Section } from "../section";

const o = copy.onboarding;
const LABELS = [o.skip, o.next, o.start, o.page_a11y];

/** 0300 OnboardingPager: a landing page raises its step numeral and fills its share of the meter; next turns into the start key on the last page. */
export function Demo() {
  const at = signal(0);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <OnboardingPager titles={o.titles.split(" | ")} bodies={o.bodies.split(" | ")} labels={LABELS} value={at()} onChange={({ index }) => at.set(index)} onSkip={() => at.set(3)} onStart={() => at.set(0)} />
          <OnboardingPager titles={o.titles.split(" | ")} bodies={o.bodies.split(" | ")} labels={LABELS} variant="ink" />
        </View>
      </Section>
    </View>
  );
}
