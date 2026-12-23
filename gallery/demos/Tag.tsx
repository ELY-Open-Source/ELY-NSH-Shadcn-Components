import { signal, View } from "nsh";
import { Button, Tag } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/feedback";
import { Section } from "../section";

const TAGS = copy.tagchip.items.split(" | ");
const SIZES = ["small", "default", "large"] as const;

/** 0074 Tag: its looks, the tags of a project, each with a button that removes it, and its sizes. */
export function Demo() {
  const tags = signal(TAGS);
  const sizes = signal<readonly (typeof SIZES)[number][]>(SIZES);
  const drop = (tag: string) => tags.set(tags().filter((other) => other !== tag));
  const restore = () => {
    tags.set(TAGS);
    sizes.set(SIZES);
  };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="items-start gap-6">
          <HStack>
            <Tag label={TAGS[0]} />
            <Tag label={TAGS[1]} variant="secondary" />
            <Tag label={TAGS[2]} variant="primary" />
          </HStack>
          <View class="min-h-6 flex-row flex-wrap items-center gap-2 pointer-coarse:min-h-11 pointer-coarse:gap-y-0">
            <Each of={tags()}>{(tag) => <Tag label={tag()} remove={copy.tagchip.remove} variant="secondary" onRemove={() => drop(tag())} />}</Each>
          </View>
          <Button label={copy.tagchip.restore} variant="outline" size="small" disabled={tags().length === TAGS.length && sizes().length === SIZES.length} onPress={restore} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="min-h-8 flex-row flex-wrap items-center gap-2 pointer-coarse:min-h-11 pointer-coarse:gap-y-0">
          <Each of={sizes()}>
            {(size) => <Tag label={TAGS[0]} remove={copy.tagchip.remove} size={size()} onRemove={() => sizes.set(sizes().filter((other) => other !== size()))} />}
          </Each>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <Tag label={TAGS[0]} remove={copy.tagchip.remove} onRemove={() => drop(TAGS[0])} disabled />
      </Section>
    </View>
  );
}
