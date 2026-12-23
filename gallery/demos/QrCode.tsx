import { View } from "nsh";
import { QrCode } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/media";
import { Section } from "../section";

/** 0094 QrCode: the code prints in from the top, then the scan rule sweeps it. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <HStack>
          <QrCode value={copy.qr.payload} label={copy.qr.label} caption={copy.qr.caption} />
          <QrCode value={copy.qr.payload} label={copy.qr.label} variant="accent" />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <QrCode value={copy.qr.payload} label={copy.qr.label} size="small" />
          <QrCode value={copy.qr.payload} label={copy.qr.label} size="large" variant="accent" />
        </HStack>
      </Section>
    </View>
  );
}
