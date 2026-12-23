import { View } from "nsh";
import { LogViewer } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const LINES = copy.log.lines.split(" | ");
const LEVELS = copy.log.levels.split(" | ");

/** 0161 LogViewer: filter by level or text; the newest line stays in view until you scroll back or pause. */
export function Demo() {
  const logs = {
    label: copy.log.label,
    lines: LINES,
    levels: LEVELS,
    placeholder: copy.log.filter_placeholder,
    clear: copy.log.clear_a11y,
    follow: copy.log.follow,
    paused: copy.log.paused,
  };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-8">
          <LogViewer {...logs} />
          <LogViewer {...logs} variant="bare" />
        </View>
      </Section>
    </View>
  );
}
