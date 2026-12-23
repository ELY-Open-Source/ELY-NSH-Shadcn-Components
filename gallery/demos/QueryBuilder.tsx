import { View } from "nsh";
import { QueryBuilder } from "ely/shadcn";
import { copy } from "../copy/forms";

const FIELDS = copy.query.fields.split(" | ");
const OPERATORS = copy.query.operators.split(" | ");

/** 0135 QueryBuilder: add a condition to join it to the first. */
export function Demo() {
  return (
    <View class="w-full max-w-2xl">
      <QueryBuilder
        title={copy.query.title}
        fields={FIELDS}
        operators={OPERATORS}
        placeholder={copy.query.value_placeholder}
        combinators={[copy.query.and, copy.query.or]}
        add={copy.query.add_rule}
        remove={copy.query.remove_a11y}
        preview={copy.query.preview_label}
      />
    </View>
  );
}
