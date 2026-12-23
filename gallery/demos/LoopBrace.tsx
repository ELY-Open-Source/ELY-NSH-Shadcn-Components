import { View } from "nsh";
import { LoopBrace } from "ely/shadcn";
import { copy } from "../copy/sequencing";
import { Section } from "../section";

const b = copy.loopbrace;
const LABELS = [b.start, b.end, b.readout, b.length];

/** 0341 LoopBrace: drag a handle to change the loop or the span between them to move it; it snaps to the bar. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.outline}>
        <LoopBrace label={b.label} values={[4, 8]} labels={LABELS} />
      </Section>
      <Section title={copy.looks.secondary}>
        <LoopBrace label={b.label} values={[0, 16]} labels={LABELS} total={32} variant="secondary" />
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <LoopBrace label={b.label} values={[2, 6]} labels={LABELS} size="small" />
          <LoopBrace label={b.label} values={[8, 12]} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
