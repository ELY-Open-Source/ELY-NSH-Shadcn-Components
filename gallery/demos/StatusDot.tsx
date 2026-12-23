import { View } from "nsh";
import { StatusDot } from "ely/shadcn";
import { copy } from "../copy/feedback";
import { Section } from "../section";

/** 0075 StatusDot: the presence of a teammate, each state in its own color and shape. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-x-6 gap-y-3">
          <StatusDot label={copy.status.online} />
          <StatusDot label={copy.status.idle} variant="idle" />
          <StatusDot label={copy.status.busy} variant="busy" />
          <StatusDot label={copy.status.offline} variant="offline" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-center gap-x-6 gap-y-3">
          <StatusDot label={copy.status.online} size="small" />
          <StatusDot label={copy.status.online} />
          <StatusDot label={copy.status.online} size="large" />
        </View>
      </Section>
    </View>
  );
}
