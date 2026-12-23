import { View } from "nsh";
import { LoopBrace } from "ely/shadcn";
import { copy } from "../copy/sequencing";
import { Section } from "../section";

const b = copy.loopbrace;
const LABELS = [b.start, b.end, b.readout, b.length];

/** 0341 LoopBrace: the handles and the brace follow the finger; a release snaps to the bar. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <LoopBrace label={b.label} values={[4, 8]} labels={LABELS} />
          <LoopBrace label={b.label} values={[0, 16]} total={32} labels={LABELS} variant="ink" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <LoopBrace label={b.label} values={[2, 6]} labels={LABELS} size="small" />
          <LoopBrace label={b.label} values={[8, 12]} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
