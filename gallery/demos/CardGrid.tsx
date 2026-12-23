import { View } from "nsh";
import { CardGrid } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const TITLES = copy.cardgrid.titles.split(" | ");
const META = copy.cardgrid.meta.split(" | ");
const NOTES = copy.masonry.captions.split(" | ");

/** 0154 CardGrid, with 0155 Masonry as its masonry variant: press a card to choose it. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-10">
          <CardGrid label={copy.cardgrid.label} titles={TITLES} meta={META} />
          <CardGrid label={copy.masonry.label} titles={NOTES} variant="masonry" />
        </View>
      </Section>
    </View>
  );
}
