import { View } from "nsh";
import { Truncate } from "ely/shadcn";
import { copy } from "../copy/typography";
import { Section } from "../section";

/** 0068 Truncate: release notes clamped to three lines, or to one. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-md gap-8">
          <Truncate text={copy.truncate.text} lines={3} more={copy.truncate.more} less={copy.truncate.less} />
          <Truncate text={copy.truncate.text} lines={1} more={copy.truncate.more} less={copy.truncate.less} />
        </View>
      </Section>
    </View>
  );
}
