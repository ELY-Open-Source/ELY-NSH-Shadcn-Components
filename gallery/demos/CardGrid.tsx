import { View } from "nsh";
import { CardGrid } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const TITLES = copy.cardgrid.titles.split(" | ");
const META = copy.cardgrid.meta.split(" | ");
const CAPTIONS = copy.masonry.captions.split(" | ");

/** 0154 CardGrid: a pressed card fills ink and draws its vermilion corner; masonry is the 0155 Masonry. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <CardGrid label={copy.cardgrid.label} titles={TITLES} meta={META} />
          <CardGrid label={copy.masonry.label} titles={CAPTIONS} variant="masonry" />
        </View>
      </Section>
    </View>
  );
}
