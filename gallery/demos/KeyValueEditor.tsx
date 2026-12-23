import { View } from "nsh";
import { KeyValueEditor } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const PAIRS = ["DATABASE_URL=postgres://db.internal:5432/app", "CACHE_TTL=3600", "LOG_LEVEL=info"];

/** 0136 KeyValueEditor: a project's environment variables. */
export function Demo() {
  const editor = (pairs: string[], variant?: "table") => (
    <KeyValueEditor
      title={copy.keyvalue.title}
      keyLabel={copy.keyvalue.key_label}
      valueLabel={copy.keyvalue.value_label}
      pairs={pairs}
      add={copy.keyvalue.add}
      remove={copy.keyvalue.remove_a11y}
      duplicate={copy.keyvalue.duplicate}
      variant={variant}
    />
  );
  return (
    <View class="w-full max-w-2xl gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-10">
          {editor(PAIRS)}
          {editor(PAIRS, "table")}
        </View>
      </Section>
      <Section title={copy.sections.states}>{editor([...PAIRS.slice(1), "LOG_LEVEL=debug"])}</Section>
    </View>
  );
}
