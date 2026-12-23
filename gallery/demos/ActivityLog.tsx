import { View } from "nsh";
import { ActivityLog } from "ely/shadcn";
import { copy } from "../copy/communication";
import { Section } from "../section";

const a = copy.activity;
const LABELS = [...a.filters.split(" | "), a.earlier, a.empty];

/** 0279 ActivityLog: entries slide in from the time column whenever the filter changes; the newest flashes its kind code. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <ActivityLog label={a.label} actors={a.actors.split(" | ")} actions={a.actions.split(" | ")} kinds={a.kinds.split(" | ")} times={a.times.split(" | ")} labels={LABELS} />
          <ActivityLog label={a.label} actors={a.actors.split(" | ")} actions={a.actions.split(" | ")} kinds={a.kinds.split(" | ")} times={a.times.split(" | ")} labels={LABELS} variant="lines" />
        </View>
      </Section>
    </View>
  );
}
