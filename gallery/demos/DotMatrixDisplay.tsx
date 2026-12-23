import { View } from "nsh";
import { DotMatrixDisplay } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const d = copy.dotmatrix;
const MESSAGES = d.messages.split(" | ");

/** 0318 DotMatrixDisplay: messages scroll through the dot window; a press steps to the next. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <DotMatrixDisplay label={d.label} messages={MESSAGES} />
          <DotMatrixDisplay label={d.label} messages={MESSAGES} value={1} variant="paper" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <DotMatrixDisplay label={d.label} messages={MESSAGES} value={2} size="small" />
          <DotMatrixDisplay label={d.label} messages={MESSAGES} size="large" />
        </View>
      </Section>
    </View>
  );
}
