import { View } from "nsh";
import { Skeleton } from "ely/shadcn";
import { copy } from "../copy/feedback";
import { Section } from "../section";

/** 0079 Skeleton: hatched blocks breathe one after another. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <Skeleton label={copy.skeleton.label} />
          <Skeleton label={copy.skeleton.label} variant="card" />
          <Skeleton label={copy.skeleton.label} variant="row" />
        </View>
      </Section>
    </View>
  );
}
