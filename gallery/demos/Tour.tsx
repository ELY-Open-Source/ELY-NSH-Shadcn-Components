import { View } from "nsh";
import { Tour } from "ely/shadcn";
import { copy } from "../copy/overlays";
import { Section } from "../section";

const KEYS = [copy.tour.back, copy.tour.next, copy.tour.skip, copy.tour.done];

/** 0195 Tour: four stops along the navigation of an app. */
export function Demo() {
  const tour = (variant?: "primary") => (
    <Tour
      start={copy.tour.start}
      targets={copy.tour.targets.split(" | ")}
      titles={copy.tour.titles.split(" | ")}
      bodies={copy.tour.bodies.split(" | ")}
      counter={copy.tour.counter}
      keys={KEYS}
      variant={variant}
    />
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-10">
          {tour()}
          {tour("primary")}
        </View>
      </Section>
    </View>
  );
}
