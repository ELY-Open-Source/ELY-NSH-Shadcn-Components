import { View } from "nsh";
import { PresenceAvatars } from "ely/shadcn";
import { copy } from "../copy/communication";
import { Section } from "../section";

const p = copy.presence;
const LABELS = [...p.statuses.split(" | "), p.more, p.more_a11y];
const NAMES = copy.call.names.split(" | ");
const STATUSES = [0, 2, 1, 0, 3, 0];

/** 0276 PresenceAvatars: the hovered face rises with its name tag; the count key slides the hidden faces out one after another. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <PresenceAvatars label={p.label} names={NAMES} statuses={STATUSES} labels={LABELS} />
          <PresenceAvatars label={p.label} names={NAMES} statuses={STATUSES} labels={LABELS} max={3} variant="roster" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <PresenceAvatars label={p.label} names={NAMES} statuses={STATUSES} labels={LABELS} size="small" />
          <PresenceAvatars label={p.label} names={NAMES} statuses={STATUSES} labels={LABELS} size="large" />
        </View>
      </Section>
    </View>
  );
}
