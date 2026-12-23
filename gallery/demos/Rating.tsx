import { View } from "nsh";
import { Rating } from "ely/shadcn";
import { copy } from "../copy/numeric";
import { Section } from "../section";

/** 0054 Rating: stars for an opinion, bars for a priority. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-12">
          <Rating label={copy.rating.label} value={4} step={copy.rating.star} format={copy.rating.value} />
          <Rating label={copy.priority.label} value={3} total={4} step={copy.priority.step} format={copy.rating.value} variant="bars" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-12">
          <Rating label={copy.size.small} value={3} step={copy.rating.star} size="small" />
          <Rating label={copy.size.default} value={3} step={copy.rating.star} />
          <Rating label={copy.size.large} value={3} step={copy.rating.star} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <Rating label={copy.rating.label} value={4} step={copy.rating.star} format={copy.rating.value} disabled />
      </Section>
    </View>
  );
}
