import { View } from "nsh";
import { Tour } from "ely/shadcn";
import { copy } from "../copy/overlays";
import { Section } from "../section";

const KEYS = [copy.tour.back, copy.tour.next, copy.tour.skip, copy.tour.done];

/** 0195 Tour: each bubble drops in at its control; the vermilion rule grows stop by stop. */
export function Demo() {
  const tour = (variant?: "ink") => (
    <Tour start={copy.tour.start} targets={copy.tour.targets.split(" | ")} titles={copy.tour.titles.split(" | ")} bodies={copy.tour.bodies.split(" | ")} counter={copy.tour.counter} keys={KEYS} variant={variant} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-8">
          {tour()}
          {tour("ink")}
        </View>
      </Section>
    </View>
  );
}
