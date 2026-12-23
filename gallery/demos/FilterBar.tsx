import { signal, View } from "nsh";
import { FilterBar } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const FILTERS = copy.filterbar.filters.split(" | ");
const LEFT = [840, 612, 208, 96, 37];

/** 0132 FilterBar: remove a filter, add it back or clear them all. */
export function Demo() {
  const bar = (variant?: "card") => {
    const on = signal(FILTERS.slice(0, 2));
    return (
      <FilterBar
        label={copy.filterbar.label}
        filters={on()}
        add={copy.filterbar.add}
        clear={copy.filterbar.clear}
        remove={copy.filterbar.remove_a11y}
        count={copy.filterbar.count}
        results={LEFT[on().length]}
        variant={variant}
        onRemove={({ index }) => on.set(on().filter((_, i) => i !== index))}
        onAdd={() => on.set([...on(), ...FILTERS.filter((name) => !on().includes(name)).slice(0, 1)])}
        onClear={() => on.set([])}
      />
    );
  };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-8">
          {bar()}
          {bar("card")}
        </View>
      </Section>
    </View>
  );
}
