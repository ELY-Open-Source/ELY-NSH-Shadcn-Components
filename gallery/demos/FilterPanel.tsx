import { signal, View } from "nsh";
import { FilterPanel } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const GROUPS = copy.filterpanel.groups.split(" | ");
const OPTIONS = copy.filterpanel.options.split(" | ");
const ALL = 240;
const STEP = 23;

/** 0133 FilterPanel: the tally rolls up as chips turn on; apply carries the live count. */
export function Demo() {
  const picked = signal(0);
  const panel = (variant?: "rail") => (
    <FilterPanel title={copy.filterpanel.title} groups={GROUPS} options={OPTIONS} apply={copy.filterpanel.count} reset={copy.filterpanel.reset} results={Math.max(0, ALL - STEP * picked())} variant={variant} onChange={({ value }) => picked.set(value.length)} onReset={() => picked.set(0)} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {panel()}
          {panel("rail")}
        </View>
      </Section>
    </View>
  );
}
