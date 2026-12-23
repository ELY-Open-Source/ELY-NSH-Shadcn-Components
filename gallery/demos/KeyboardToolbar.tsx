import { signal, View } from "nsh";
import { KeyboardToolbar } from "ely/shadcn";
import { copy } from "../copy/mobile";
import { Section } from "../section";

const k = copy.kbtool;
const LABELS = [k.prev_a11y, k.next_a11y, k.done];
const FIELDS = k.fields.split(" | ");

/** 0298 KeyboardToolbar: previous and next step the focus as the rail mark slides along; done closes the keyboard. */
export function Demo() {
  const values = signal(FIELDS.map(() => ""));
  const change = ({ field, text }: { field: number; text: string }) => values.set(values().map((v, n) => (n === field ? text : v)));
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <KeyboardToolbar label={k.label} fields={FIELDS} placeholders={k.placeholders.split(" | ")} values={values()} labels={LABELS} onChange={change} />
          <KeyboardToolbar label={k.label} fields={FIELDS} placeholders={k.placeholders.split(" | ")} values={values()} labels={LABELS} onChange={change} variant="ink" />
        </View>
      </Section>
    </View>
  );
}
