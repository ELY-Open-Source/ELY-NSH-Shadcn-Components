import { View } from "nsh";
import { StatusBar } from "ely/shadcn";
import { copy } from "../copy/desktop";
import { Section } from "../section";

const s = copy.statusbar;

/** 0285 StatusBar: a new message rises in and dims after a while; a readout flashes its rule when its value changes. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <StatusBar label={s.label} items={s.items.split(" | ")} values={s.values.split(" | ")} message={s.message} />
          <StatusBar label={s.label} items={s.items.split(" | ")} values={s.values.split(" | ")} message={s.message} variant="ink" />
        </View>
      </Section>
    </View>
  );
}
