import { signal, View } from "nsh";
import { FilterBar } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const FILTERS = copy.filterbar.filters.split(" | ");
const PER = 37;

/** 0132 FilterBar: tags pop in, the count blinks accent as it changes. */
export function Demo() {
  const on = signal(FILTERS);
  const bar = (variant?: "tray") => (
    <FilterBar
      label={copy.filterbar.label}
      filters={on()}
      add={copy.filterbar.add}
      clear={copy.filterbar.clear}
      remove={copy.filterbar.remove_a11y}
      count={copy.filterbar.count}
      results={PER * (FILTERS.length - on().length + 1)}
      variant={variant}
      onRemove={({ index }) => on.set(on().filter((_, i) => i !== index))}
      onAdd={() => on.set(FILTERS.slice(0, Math.min(FILTERS.length, on().length + 1)))}
      onClear={() => on.set([])}
    />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {bar()}
          {bar("tray")}
        </View>
      </Section>
    </View>
  );
}
