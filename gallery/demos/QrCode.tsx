import { View } from "nsh";
import { QrCode } from "ely/shadcn";
import { copy } from "../copy/media";
import { Section } from "../section";

const PREVIEW = "https://acme-web-git-main.example.com";

/** 0094 QrCode: dark on white in both modes, with square or round modules. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap items-start gap-6">
          <QrCode value={PREVIEW} label={copy.qr.label} caption={copy.qr.caption} />
          <QrCode value={PREVIEW} label={copy.qr.label} variant="round" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-6">
          <QrCode value={PREVIEW} label={copy.qr.label} size="small" />
          <QrCode value={PREVIEW} label={copy.qr.label} />
          <QrCode value={PREVIEW} label={copy.qr.label} size="large" />
        </View>
      </Section>
    </View>
  );
}
