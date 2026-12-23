import { View } from "nsh";
import { AvatarGroup } from "ely/shadcn";
import { copy } from "../copy/media";
import { Section } from "../section";

const NAMES = [...copy.avatar.names.split(" | "), ...copy.avatar.names.split(" | ")];

/** 0089 AvatarGroup: hover, focus or press the stack to fan it out along its rail. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <AvatarGroup names={NAMES} label={copy.avatars.label} max={4} overflow={copy.avatars.overflow} more={copy.avatars.more} />
          <AvatarGroup names={NAMES.slice(0, 3)} label={copy.avatars.label} overflow={copy.avatars.overflow} more={copy.avatars.more} variant="row" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <AvatarGroup names={NAMES} label={copy.avatars.label} max={3} overflow={copy.avatars.overflow} more={copy.avatars.more} size="small" />
          <AvatarGroup names={NAMES} label={copy.avatars.label} max={3} overflow={copy.avatars.overflow} more={copy.avatars.more} size="large" />
        </View>
      </Section>
    </View>
  );
}
