import { View } from "nsh";
import { MonoReadout } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/typography";
import { Section } from "../section";

/** 0072 MonoReadout: lit digits over unlit 8 segments, in an ink window or a hairline frame. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <HStack>
          <MonoReadout label={copy.readout.label} value="440.00" unit={copy.readout.unit} places={7} />
          <MonoReadout label={copy.readout.label2} value="12.06" unit={copy.readout.unit2} places={4} variant="frame" />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <MonoReadout label={copy.readout.label2} value="5.00" unit={copy.readout.unit2} places={4} size="small" />
          <MonoReadout label={copy.readout.label2} value="5.00" unit={copy.readout.unit2} places={4} size="large" />
        </HStack>
      </Section>
    </View>
  );
}
