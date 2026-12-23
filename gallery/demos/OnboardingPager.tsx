import { signal, View } from "nsh";
import { OnboardingPager } from "ely/shadcn";
import { copy } from "../copy/mobile";
import { Section } from "../section";

const TITLES = copy.onboarding.titles.split(" | ");
const BODIES = copy.onboarding.bodies.split(" | ");
const LABELS = [copy.onboarding.skip, copy.onboarding.next, copy.onboarding.start, copy.onboarding.page_a11y];

/** 0300 OnboardingPager: swipe, press a dot or go on; start and skip are the app's. */
export function Demo() {
  const phone = (variant?: "inline") => {
    const at = signal(0);
    return (
      <View class="h-120 w-full max-w-sm overflow-hidden rounded-xl border border-border">
        <OnboardingPager
          titles={TITLES}
          bodies={BODIES}
          glyphs={["branch", "upload", "link", "globe"]}
          labels={LABELS}
          value={at()}
          variant={variant}
          onChange={({ index }) => at.set(index)}
          onSkip={() => at.set(TITLES.length - 1)}
          onStart={() => at.set(0)}
        />
      </View>
    );
  };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {phone()}
          {phone("inline")}
        </View>
      </Section>
    </View>
  );
}
