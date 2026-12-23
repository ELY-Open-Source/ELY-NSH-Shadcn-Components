import { View } from "nsh";
import { UserCard } from "ely/shadcn";
import take from "../assets/take2.png?url";
import { copy } from "../copy/communication";
import { Section } from "../section";

const u = copy.usercard;
const LABELS = [u.role, u.status, u.location, u.message, u.call];

/** 0282 UserCard: the hatched band slides across, the avatar drops onto its edge and the figures rise in turn. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <UserCard name={u.name} bio={u.bio} src={take} stats={u.stats.split(" | ")} values={u.values.split(" | ")} labels={LABELS} />
          <UserCard name={u.name} bio={u.bio} stats={u.stats.split(" | ")} values={u.values.split(" | ")} labels={LABELS} presence={2} variant="hover" />
        </View>
      </Section>
    </View>
  );
}
