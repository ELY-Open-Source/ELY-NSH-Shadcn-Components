import { signal, View } from "nsh";
import { Kanban } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const COLUMNS = copy.kanban.columns.split(" | ");
const TASKS = copy.kanban.cards.split(" | ");
const LANES = [0, 0, 0, 1, 1, 2, 2];
const FIRST = 5;

/** 0153 Kanban: drag a card to another place, with a finger after a long press; its buttons send it one column on or back, the plus adds the next task. */
export function Demo() {
  const board = { label: copy.kanban.label, columns: COLUMNS, shift: copy.kanban.move_a11y, empty: copy.kanban.empty_column };
  const lanes = signal(LANES.slice(0, FIRST));
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-10">
          <Kanban
            {...board}
            cards={TASKS.slice(0, lanes().length)}
            lanes={lanes()}
            add={lanes().length < TASKS.length ? copy.kanban.add_card : ""}
            onMove={({ card, column }) => lanes.set(lanes().map((lane, i) => (i === card ? column : lane)))}
            onAdd={({ value }) => lanes.set([...lanes(), value])}
          />
          <Kanban {...board} cards={TASKS} lanes={LANES} variant="lanes" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <Kanban {...board} cards={TASKS.slice(0, 3)} lanes={[0, 0, 1]} />
      </Section>
    </View>
  );
}
