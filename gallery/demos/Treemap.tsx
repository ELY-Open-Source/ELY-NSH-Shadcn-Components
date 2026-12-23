import { View } from "nsh";
import { Treemap } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

const PACKAGES = ["react-dom", "app", "lodash", "zod", "date-fns", "clsx"];
const SIZES = [132, 96, 71, 54, 22, 4];

/** 0225 Treemap: point at a tile or press a name for its size and share. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.treemap.tiles}>
        <View class="w-full max-w-xl">
          <Treemap label={copy.treemap.packages} items={PACKAGES} values={SIZES} unit="KB" />
        </View>
      </Section>
      <Section title={copy.treemap.outline}>
        <View class="w-full max-w-xl">
          <Treemap label={copy.treemap.packages} items={PACKAGES} values={SIZES} unit="KB" variant="outline" />
        </View>
      </Section>
    </View>
  );
}
