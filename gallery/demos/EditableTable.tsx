import { View } from "nsh";
import { EditableTable } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const COLUMNS = copy.edittable.columns.split(" | ");
const ROWS = copy.edittable.rows.split(" | ").map((row) => row.split(" / "));

/** 0143 EditableTable: a kept edit flashes vermilion; a word in a number cell shakes and reverts. */
export function Demo() {
  const table = (variant?: "sheet") => (
    <EditableTable label={copy.edittable.label} columns={COLUMNS} rows={ROWS} edit={copy.edittable.edit_a11y} invalid={copy.edittable.invalid} variant={variant} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {table()}
          {table("sheet")}
        </View>
      </Section>
    </View>
  );
}
