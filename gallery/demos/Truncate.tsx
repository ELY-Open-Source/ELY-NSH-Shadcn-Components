import { View } from "nsh";
import { Truncate } from "ely/shadcn";
import { copy } from "../copy/typography";
import { Section } from "../section";

/** 0068 Truncate: clipped under a dotted fold; the key opens and closes it. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6 w-80">
          <Truncate text={copy.truncate.text} more={copy.truncate.more} less={copy.truncate.less} />
          <Truncate text={copy.truncate.text} lines={4} more={copy.truncate.more} less={copy.truncate.less} />
        </View>
      </Section>
    </View>
  );
}
