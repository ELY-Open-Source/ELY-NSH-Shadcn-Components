import { View } from "nsh";
import { StatusBar } from "ely/shadcn";
import { copy } from "../copy/desktop";
import { Section } from "../section";

const ITEMS = copy.statusbar.items.split(" | ");
const VALUES = ["main", "Ln 12, Col 4", "UTF-8", "0"];

/** 0285 StatusBar: a new message slides up; a readout that changes lights up for a moment. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <StatusBar label={copy.statusbar.label} items={ITEMS} values={VALUES} message={copy.statusbar.message} />
          <StatusBar label={copy.statusbar.label} items={ITEMS} values={VALUES} message={copy.statusbar.message} variant="primary" />
        </View>
      </Section>
    </View>
  );
}
