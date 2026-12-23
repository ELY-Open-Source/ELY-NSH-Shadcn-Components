import { View } from "nsh";
import { Skeleton } from "ely/shadcn";
import { copy } from "../copy/feedback";
import { Section } from "../section";

/** 0079 Skeleton: the shapes of a text, a list row and a card while they load. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-10">
          <View class="w-full max-w-xs gap-10">
            <Skeleton label={copy.skeleton.label} />
            <Skeleton label={copy.skeleton.label} variant="row" />
          </View>
          <View class="w-full max-w-xs">
            <Skeleton label={copy.skeleton.label} variant="card" />
          </View>
        </View>
      </Section>
    </View>
  );
}
