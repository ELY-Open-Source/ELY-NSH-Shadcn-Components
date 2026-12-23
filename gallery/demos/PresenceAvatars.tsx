import { signal, View } from "nsh";
import { PresenceAvatars, UserCard } from "ely/shadcn";
import { copy } from "../copy/communication";
import { Section } from "../section";

const p = copy.presence;
const WORDS = p.statuses.split(" | ");
const LABELS = [...WORDS, p.more, p.more_a11y];
const NAMES = ["Mira Tanaka", "Jonas Lind", "Devon Chen", "Ravi Patel", "Claire Vogel", "Sora Kato"];
const STATUSES = [0, 2, 1, 0, 3, 0];

/** 0276 PresenceAvatars: point at one for the name, press one to see who it is. */
export function Demo() {
  const picked = signal(0);
  const pick = ({ index }: { index: number }) => picked.set(index);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <PresenceAvatars label={p.label} names={NAMES} statuses={STATUSES} labels={LABELS} onSelect={pick} />
          <UserCard name={NAMES[picked()]} labels={[copy.usercard.role, WORDS[STATUSES[picked()]]]} presence={STATUSES[picked()]} variant="compact" />
        </View>
      </Section>
      <Section title={copy.looks.list}>
        <View class="w-full max-w-64">
          <PresenceAvatars label={p.label} names={NAMES} statuses={STATUSES} labels={LABELS} max={3} variant="list" onSelect={pick} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <PresenceAvatars label={p.label} names={NAMES} statuses={STATUSES} labels={LABELS} size="small" onSelect={pick} />
          <PresenceAvatars label={p.label} names={NAMES} statuses={STATUSES} labels={LABELS} onSelect={pick} />
          <PresenceAvatars label={p.label} names={NAMES} statuses={STATUSES} labels={LABELS} size="large" onSelect={pick} />
        </View>
      </Section>
    </View>
  );
}
