import { signal, View } from "nsh";
import { Button, Tag } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/feedback";
import { Section } from "../section";

const TAGS = copy.tagchip.items.split(" | ");

/** 0074 Tag: its looks, and the tags of a project, each with a button that removes it. */
export function Demo() {
  const tags = signal(TAGS);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="items-start gap-6">
          <HStack>
            <Tag label={TAGS[0]} />
            <Tag label={TAGS[1]} variant="secondary" />
            <Tag label={TAGS[2]} variant="primary" />
          </HStack>
          <View class="min-h-6 flex-row flex-wrap items-center gap-2">
            <Each of={tags()}>{(tag) => <Tag label={tag()} remove={copy.tagchip.remove} variant="secondary" onRemove={() => tags.set(tags().filter((other) => other !== tag()))} />}</Each>
          </View>
          <Button label={copy.tagchip.restore} variant="outline" size="small" disabled={tags().length === TAGS.length} onPress={() => tags.set(TAGS)} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <Tag label={TAGS[0]} remove={copy.tagchip.remove} size="small" />
          <Tag label={TAGS[0]} remove={copy.tagchip.remove} />
          <Tag label={TAGS[0]} remove={copy.tagchip.remove} size="large" />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <Tag label={TAGS[0]} remove={copy.tagchip.remove} disabled />
      </Section>
    </View>
  );
}
