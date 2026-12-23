import { View } from "nsh";
import { Text } from "ely/shadcn";
import { copy, fill } from "../copy/typography";
import { Section } from "../section";

const SAMPLE = fill(copy.dialog.body, { id: "R-0042" });

/** 0059 Text: body copy in its three inks. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-2">
          <Text text={SAMPLE} />
          <Text text={SAMPLE} variant="muted" />
          <View class="rounded-md border-2 border-border bg-card p-4">
            <Text text={SAMPLE} variant="card" />
          </View>
        </View>
      </Section>
    </View>
  );
}
