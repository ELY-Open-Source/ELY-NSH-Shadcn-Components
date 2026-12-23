import { type JSX, View } from "nsh";
import { FormSection, Slider, Switch, TextField } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const TITLES = copy.formsection.titles.split(" | ");
const LINES = copy.formsection.descriptions.split(" | ");
const MEMORY = { min: 128, max: 3008, step: 64 };

/** 0124 FormSection: a long form in parts that fold. */
export function Demo() {
  const fields: (() => JSX.Element)[] = [
    () => (
      <View class="gap-6">
        <TextField label={copy.formsection.build_label} value="npm run build" />
        <TextField label={copy.formsection.output_label} value="dist" />
      </View>
    ),
    () => <Slider label={copy.formsection.memory_label} value={[1024]} range={MEMORY} format={copy.formsection.memory_value} />,
    () => <Switch label={copy.formsection.alerts_label} checked variant="row" />,
  ];
  const sections = (variant?: "card") =>
    TITLES.map((title, i) => (
      <FormSection title={title} description={LINES[i]} index={String(i + 1)} expanded={i === 0} expand={copy.formsection.expand_a11y} collapse={copy.formsection.collapse_a11y} variant={variant}>
        {fields[i]()}
      </FormSection>
    ));
  return (
    <View class="w-full max-w-xl gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-10">
          <View>{sections()}</View>
          <View class="gap-3">{sections("card")}</View>
        </View>
      </Section>
    </View>
  );
}
