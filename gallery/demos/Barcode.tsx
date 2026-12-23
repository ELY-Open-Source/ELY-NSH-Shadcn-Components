import { View } from "nsh";
import { Barcode } from "ely/shadcn";
import { copy } from "../copy/media";
import { Section } from "../section";

const INVOICE = "INV-2026-0042";

/** 0095 Barcode: a Code 128 symbol with its value, or the bars alone. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <Barcode value={INVOICE} label={copy.barcode.label} />
          <Barcode value={INVOICE} label={copy.barcode.label} variant="compact" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <Barcode value={INVOICE} label={copy.barcode.label} size="small" />
          <Barcode value={INVOICE} label={copy.barcode.label} />
          <Barcode value={INVOICE} label={copy.barcode.label} size="large" />
        </View>
      </Section>
    </View>
  );
}
