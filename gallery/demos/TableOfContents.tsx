import { signal, View } from "nsh";
import { TableOfContents } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const HEADINGS = copy.toc.headings.split(" | ");
const LEVELS = [0, 1, 1, 0, 1, 1, 0];

/** 0177 TableOfContents: beside a line that marks the heading in view, or with section numbers. */
export function Demo() {
  const at = signal(1);
  const contents = (variant?: "numbered") => (
    <View class="w-60">
      <TableOfContents title={copy.toc.title} headings={HEADINGS} levels={LEVELS} current={at()} label={copy.toc.current_a11y} variant={variant} onJump={({ index }) => at.set(index)} />
    </View>
  );
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>{contents()}</Section>
      <Section title={copy.looks.numbered}>{contents("numbered")}</Section>
    </View>
  );
}
