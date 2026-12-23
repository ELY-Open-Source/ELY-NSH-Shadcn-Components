import { View } from "nsh";
import { EditableTable } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const COLUMNS = copy.edittable.columns.split(" | ");
const LIMITS = copy.edittable.rows.split(" | ").map((row) => row.split(" / "));

/** 0143 EditableTable: press a value to change it; a word in the place of a number is refused. */
export function Demo() {
  const limits = { label: copy.edittable.label, columns: COLUMNS, rows: LIMITS, edit: copy.edittable.edit_a11y, invalid: copy.edittable.invalid };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-lg gap-8">
          <EditableTable {...limits} />
          <EditableTable {...limits} variant="plain" />
        </View>
      </Section>
    </View>
  );
}
