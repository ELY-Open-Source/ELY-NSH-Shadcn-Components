import { View } from "nsh";
import { Code, Text } from "ely/shadcn";
import { copy } from "../copy/typography";
import { Section } from "../section";

/** 0063 Code: a command on a muted chip or an ink chip, inside a sentence. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <View class="flex-row flex-wrap items-center">
            <Text text={copy.code.before} />
            <Code text={copy.code.text} />
            <Text text={copy.code.after} />
          </View>
          <View class="flex-row flex-wrap items-center">
            <Text text={copy.code.before} />
            <Code text={copy.code.text} variant="ink" />
            <Text text={copy.code.after} />
          </View>
        </View>
      </Section>
    </View>
  );
}
