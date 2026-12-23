import { View } from "nsh";
import { Barcode } from "ely/shadcn";
import { copy } from "../copy/media";
import { Section } from "../section";

/** 0095 Barcode: the bars print in left to right over the serial. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <Barcode value={copy.barcode.value} label={copy.barcode.label} />
          <Barcode value={copy.barcode.value} label={copy.barcode.label} variant="plate" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <Barcode value={copy.barcode.value} label={copy.barcode.label} size="small" />
          <Barcode value={copy.barcode.value} label={copy.barcode.label} size="large" />
        </View>
      </Section>
    </View>
  );
}
