import { signal, View } from "nsh";
import { AvatarGroup } from "ely/shadcn";
import { copy } from "../copy/media";
import { Section } from "../section";

const TEAM = ["Maya Chen", "Jonas Lind", "Devon Park", "Ines Costa", "Omar Haddad", "Priya Nair"];

/** 0089 AvatarGroup: the faces of a project; the stack spreads apart under a pointer or after a press, a press on the row shows everyone. */
export function Demo() {
  const all = signal(false);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <AvatarGroup names={TEAM} label={copy.avatars.label} overflow="+{n}" more={copy.avatars.more} />
          <AvatarGroup
            names={TEAM}
            max={all() ? TEAM.length : 4}
            label={copy.avatars.label}
            overflow="+{n}"
            more={copy.avatars.more}
            variant="row"
            onPress={() => all.set(!all())}
          />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <AvatarGroup names={TEAM} max={3} label={copy.avatars.label} overflow="+{n}" more={copy.avatars.more} size="small" />
          <AvatarGroup names={TEAM} max={3} label={copy.avatars.label} overflow="+{n}" more={copy.avatars.more} />
          <AvatarGroup names={TEAM} max={3} label={copy.avatars.label} overflow="+{n}" more={copy.avatars.more} size="large" />
        </View>
      </Section>
    </View>
  );
}
