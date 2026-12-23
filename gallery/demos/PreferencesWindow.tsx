import { View } from "nsh";
import { PreferencesWindow } from "ely/shadcn";
import { copy } from "../copy/desktop";
import { Section } from "../section";

const p = copy.prefs;
const LABELS = [p.title, p.reset, p.close_a11y];
const CHOICES = [p.rate_choices.split(" | "), p.buffer_choices.split(" | "), [], [], [], [], [], []];

/** 0292 PreferencesWindow: the rail's red marker slides to the chosen category as its rows rise in; reset flashes the rows it puts back. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <PreferencesWindow labels={LABELS} categories={p.categories.split(" | ")} members={[0, 0, 1, 1, 2, 2, 3, 3]} rows={p.rows.split(" | ")} hints={p.hints.split(" | ")} choices={CHOICES} values={[1, 1, 1, 0, 1, 0, 1, 0]} />
          <PreferencesWindow labels={LABELS} categories={p.categories.split(" | ")} members={[0, 0, 1, 1, 2, 2, 3, 3]} rows={p.rows.split(" | ")} hints={p.hints.split(" | ")} choices={CHOICES} values={[1, 1, 1, 0, 1, 0, 1, 0]} variant="plain" />
        </View>
      </Section>
    </View>
  );
}
