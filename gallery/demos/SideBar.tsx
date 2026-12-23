import { signal, View } from "nsh";
import { SideBar } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const SECTIONS = copy.sidebar.sections.split(" | ");
const ROWS = copy.sidebar.items.split(" | ").map((row) => row.split(" / "));
const TOGGLE = [copy.sidebar.collapse_a11y, copy.sidebar.expand_a11y];

/** 0164 SideBar: the vermilion rail slides to the chosen row; folding fades the names to their code plates. */
export function Demo() {
  const at = signal(0);
  const side = (variant?: "ink") => (
    <View class="h-96">
      <SideBar label={copy.sidebar.label} sections={SECTIONS} items={ROWS.map((row) => row[1])} members={ROWS.map((row) => Number(row[0]))} current={at()} toggle={TOGGLE} footer={copy.sidebar.footer} variant={variant} onNavigate={({ index }) => at.set(index)} />
    </View>
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          {side()}
          {side("ink")}
        </View>
      </Section>
    </View>
  );
}
