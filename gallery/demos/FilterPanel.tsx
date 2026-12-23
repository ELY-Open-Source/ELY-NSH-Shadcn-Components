import { signal, View } from "nsh";
import { FilterPanel } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const GROUPS = copy.filterpanel.groups.split(" | ");
const OPTIONS = copy.filterpanel.options.split(" | ");
const ALL = 240;

/** 0133 FilterPanel: the button says how many results the chosen options leave. */
export function Demo() {
  const panel = (variant?: "plain") => {
    const chosen = signal(0);
    return (
      <FilterPanel
        title={copy.filterpanel.title}
        groups={GROUPS}
        options={OPTIONS}
        apply={copy.filterpanel.apply}
        reset={copy.filterpanel.reset}
        results={Math.round(ALL / (chosen() + 1))}
        variant={variant}
        onChange={({ value }) => chosen.set(value.length)}
        onReset={() => chosen.set(0)}
      />
    );
  };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-10">
          {panel()}
          {panel("plain")}
        </View>
      </Section>
    </View>
  );
}
