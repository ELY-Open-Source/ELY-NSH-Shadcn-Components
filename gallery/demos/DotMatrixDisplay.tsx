import { View } from "nsh";
import { DotMatrixDisplay } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const d = copy.dotmatrix;
const MESSAGES = d.messages.split(" | ");

/** 0318 DotMatrixDisplay: press it for the next message; one that does not fit runs along. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <DotMatrixDisplay label={d.label} messages={MESSAGES} size="large" />
          <DotMatrixDisplay label={d.label} messages={MESSAGES} value={1} variant="filled" size="large" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <DotMatrixDisplay label={d.label} messages={MESSAGES} value={2} size="small" />
          <DotMatrixDisplay label={d.label} messages={MESSAGES} value={2} />
        </View>
      </Section>
    </View>
  );
}
