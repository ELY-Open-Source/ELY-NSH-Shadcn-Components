import { View } from "nsh";
import { PreferencesWindow } from "ely/shadcn";
import { copy } from "../copy/desktop";
import { Section } from "../section";

const p = copy.prefs;
const SETTINGS = {
  labels: [p.title, p.reset, p.close_a11y],
  categories: p.categories.split(" | "),
  members: [0, 0, 1, 1, 2, 2, 3, 3],
  rows: p.rows.split(" | "),
  hints: p.hints.split(" | "),
  choices: [p.region_choices.split(" | "), p.output_choices.split(" | "), p.theme_choices.split(" | "), [], [], [], [], []],
  values: [0, 1, 0, 0, 1, 1, 0, 1],
};

/** 0292 PreferencesWindow: a setting with choices shows them, any other is a switch; the button puts the defaults back. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-10">
          <PreferencesWindow {...SETTINGS} />
          <PreferencesWindow {...SETTINGS} variant="plain" />
        </View>
      </Section>
    </View>
  );
}
