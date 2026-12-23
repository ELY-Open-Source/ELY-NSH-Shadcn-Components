import { View } from "nsh";
import { Avatar } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import photo from "../assets/episode.webp?url";
import { copy } from "../copy/media";
import { Section } from "../section";

/** 0088 Avatar: a photo or initials, round for people, square for teams and projects. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <HStack size="large">
          <Avatar name="Maya Chen" />
          <Avatar name="Jonas Lind" src={photo} />
          <Avatar name="Acme" variant="square" />
          <Avatar name="Devon Park" variant="solid" />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack size="large">
          <Avatar name="Maya Chen" size="small" />
          <Avatar name="Maya Chen" />
          <Avatar name="Maya Chen" size="large" />
        </HStack>
      </Section>
    </View>
  );
}
