import { View } from "nsh";
import { LogViewer } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const LINES = copy.log.lines.split(" | ");
const LEVELS = copy.log.levels.split(" | ");

/** 0161 LogViewer: errors carry a red edge, warnings a vermilion one; follow keeps the newest line in view. */
export function Demo() {
  const log = (variant?: "bare") => (
    <LogViewer label={copy.log.label} lines={LINES} placeholder={copy.log.filter_placeholder} levels={LEVELS} follow={copy.log.follow} paused={copy.log.paused} variant={variant} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {log()}
          {log("bare")}
        </View>
      </Section>
    </View>
  );
}
