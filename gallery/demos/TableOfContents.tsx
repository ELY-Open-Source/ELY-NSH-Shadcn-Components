import { signal, Text, View } from "nsh";
import { TableOfContents } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const HEADINGS = copy.toc.headings.split(" | ").map((row) => row.split(" / "));
const BODIES = copy.toc.bodies.split(" | ");

/** 0177 TableOfContents: the vermilion stop slides down the rail to the section in view. */
export function Demo() {
  const at = signal(0);
  const toc = (variant?: "numbered") => (
    <TableOfContents title={copy.toc.title} headings={HEADINGS.map((row) => row[1])} levels={HEADINGS.map((row) => Number(row[0]) - 1)} current={at()} label={copy.toc.current_a11y} variant={variant} onJump={({ index }) => at.set(index)} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          <View class="w-64">{toc()}</View>
          <View class="w-64">{toc("numbered")}</View>
        </View>
      </Section>
      <Text class="w-full max-w-96 text-sm text-muted-foreground">{BODIES[at()]}</Text>
    </View>
  );
}
