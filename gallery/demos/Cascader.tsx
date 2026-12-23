import { View } from "nsh";
import { Cascader, type CascaderProps } from "ely/shadcn";
import { copy } from "../copy/selection";
import { Section } from "../section";

const COUNTRIES = copy.cascader.countries.split(" | ");
const CITIES = copy.cascader.cities.split(" | ");
const REGIONS = copy.cascader.continents.split(" | ").map((continent, i) => ({
  id: continent,
  label: continent,
  children: COUNTRIES.slice(i * 3, i * 3 + 3).map((country, j) => ({
    id: country,
    label: country,
    children: CITIES.slice((i * 3 + j) * 2, (i * 3 + j) * 2 + 2).map((city) => ({ id: city, label: city })),
  })),
}));
const PATH = [REGIONS[1].id, COUNTRIES[3], CITIES[6]];

/** 0036 Cascader: continent, country, city, a column each; phones show one column at a time. */
export function Demo() {
  const region = (props?: Partial<CascaderProps>) => <Cascader label={copy.cascader.label} items={REGIONS} placeholder={copy.cascader.placeholder} back={copy.cascader.back} separator=" / " {...props} />;
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          <View class="w-full max-w-xs">{region({ value: PATH })}</View>
          <View class="w-full max-w-xs">{region()}</View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-6">
          <View class="w-48">{region({ label: copy.size.small, size: "small" })}</View>
          <View class="w-48">{region({ label: copy.size.default })}</View>
          <View class="w-48">{region({ label: copy.size.large, size: "large" })}</View>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-full max-w-xs">{region({ value: PATH, disabled: true })}</View>
      </Section>
    </View>
  );
}
