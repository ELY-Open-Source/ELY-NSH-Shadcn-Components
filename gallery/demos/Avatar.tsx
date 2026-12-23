import { View } from "nsh";
import { Avatar } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import take from "../assets/take2.png?url";
import { copy } from "../copy/media";
import { Section } from "../section";

const NAMES = copy.avatar.names.split(" | ");

/** 0088 Avatar: initials in a ruled square with its registration notch; a photo fades in over them. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <HStack>
          <Avatar name={NAMES[0]} />
          <Avatar name={NAMES[1]} variant="square" />
          <Avatar name={NAMES[2]} variant="solid" />
          <Avatar name={NAMES[0]} src={take} />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <Avatar name={NAMES[1]} size="small" />
          <Avatar name={NAMES[1]} />
          <Avatar name={NAMES[1]} size="large" />
        </HStack>
      </Section>
    </View>
  );
}
