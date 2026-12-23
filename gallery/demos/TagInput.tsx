import { View } from "nsh";
import { TagInput } from "ely/shadcn";
import { copy } from "../copy/inputs";
import { Section } from "../section";

const TAGS = copy.tag.initial.split(" | ");

/** 0025 TagInput: Return adds the tag typed, a chip's button or Backspace takes one out. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          <View class="w-full max-w-xs">
            <TagInput label={copy.tag.label} tags={TAGS} placeholder={copy.tag.placeholder} remove={copy.tag.remove} />
          </View>
          <View class="w-full max-w-xs">
            <TagInput label={copy.tag.label} tags={TAGS} placeholder={copy.tag.placeholder} remove={copy.tag.remove} variant="outline" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="w-full max-w-xs gap-6">
          <TagInput label={copy.size.small} tags={TAGS.slice(0, 2)} placeholder={copy.tag.placeholder} remove={copy.tag.remove} size="small" />
          <TagInput label={copy.size.default} tags={TAGS.slice(0, 2)} placeholder={copy.tag.placeholder} remove={copy.tag.remove} />
          <TagInput label={copy.size.large} tags={TAGS.slice(0, 2)} placeholder={copy.tag.placeholder} remove={copy.tag.remove} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="flex-row flex-wrap gap-6">
          <View class="w-full max-w-xs">
            <TagInput label={copy.tag.label} placeholder={copy.tag.placeholder} remove={copy.tag.remove} />
          </View>
          <View class="w-full max-w-xs">
            <TagInput label={copy.tag.label} tags={TAGS.slice(0, 2)} placeholder={copy.tag.placeholder} remove={copy.tag.remove} disabled />
          </View>
        </View>
      </Section>
    </View>
  );
}
