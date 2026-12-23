import { View } from "nsh";
import { QueryBuilder } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

/** 0135 QueryBuilder: a new rule slides in off the rail; the readout retypes the query. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <QueryBuilder
          title={copy.query.title}
          fields={copy.query.fields.split(" | ")}
          operators={copy.query.operators.split(" | ")}
          placeholder={copy.query.value_placeholder}
          combinators={[copy.query.and, copy.query.or]}
          add={copy.query.add_rule}
          remove={copy.query.remove_a11y}
          preview={copy.query.preview_label}
        />
      </Section>
    </View>
  );
}
