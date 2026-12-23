import { View } from "nsh";
import { Kanban } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const COLUMNS = copy.kanban.columns.split(" | ");
const CARDS = copy.kanban.cards.split(" | ").map((card) => card.split(" / "));

/** 0153 Kanban: the move keys step a card between columns; it pops in with a vermilion edge. */
export function Demo() {
  const board = (cards: string[][], variant?: "lanes") => (
    <Kanban label={copy.kanban.label} columns={COLUMNS} cards={cards.map((card) => card[1])} lanes={cards.map((card) => Number(card[0]))} add={copy.kanban.add_card} shift={copy.kanban.move_a11y} empty={copy.kanban.empty_column} variant={variant} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {board(CARDS)}
          {board(CARDS, "lanes")}
        </View>
      </Section>
      <Section title={copy.sections.states}>{board(CARDS.filter((card) => card[0] !== "2"))}</Section>
    </View>
  );
}
