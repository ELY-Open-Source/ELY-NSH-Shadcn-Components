import { View } from "nsh";
import { KeyboardToolbar } from "ely/shadcn";
import { copy } from "../copy/mobile";
import { Section } from "../section";

const FIELDS = copy.kbtool.fields.split(" | ");
const PLACEHOLDERS = copy.kbtool.placeholders.split(" | ");
const LABELS = [copy.kbtool.prev_a11y, copy.kbtool.next_a11y, copy.kbtool.done];

/** 0298 KeyboardToolbar: on iOS the bar rides the keyboard; elsewhere it stands under the fields. */
export function Demo() {
  const phone = (variant?: "floating") => (
    <View class="h-96 w-full max-w-sm overflow-hidden rounded-xl border border-border bg-background">
      <KeyboardToolbar label={copy.kbtool.label} fields={FIELDS} placeholders={PLACEHOLDERS} labels={LABELS} variant={variant} />
    </View>
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {phone()}
          {phone("floating")}
        </View>
      </Section>
    </View>
  );
}
