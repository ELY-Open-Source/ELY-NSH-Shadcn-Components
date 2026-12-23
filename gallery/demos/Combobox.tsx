import { View } from "nsh";
import { Combobox, type ComboboxProps } from "ely/shadcn";
import { copy } from "../copy/selection";
import { Section } from "../section";

const FRAMEWORKS = ["Next.js", "SvelteKit", "Nuxt", "Remix", "Astro", "Gatsby", "SolidStart", "Angular", "Vite", "Eleventy"].map((title) => ({ value: title, title }));

/** 0029 Combobox: a box like a select's, whose list narrows to what is typed. */
export function Demo() {
  const framework = (props?: Partial<ComboboxProps>) => (
    <Combobox label={copy.combobox.label} items={FRAMEWORKS} placeholder={copy.combobox.placeholder} search={copy.combobox.search} empty={copy.combobox.empty} {...props} />
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          <View class="w-full max-w-xs">{framework({ value: "Next.js" })}</View>
          <View class="w-full max-w-xs">{framework()}</View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-6">
          <View class="w-48">{framework({ label: copy.size.small, size: "small" })}</View>
          <View class="w-48">{framework({ label: copy.size.default })}</View>
          <View class="w-48">{framework({ label: copy.size.large, size: "large" })}</View>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-full max-w-xs">{framework({ value: "Astro", disabled: true })}</View>
      </Section>
    </View>
  );
}
