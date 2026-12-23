import { signal, Text, View } from "nsh";
import { UserCard } from "ely/shadcn";
import { copy } from "../copy/communication";
import { Section } from "../section";

const u = copy.usercard;
const [ONLINE, , BUSY] = copy.presence.statuses.split(" | ");
const NAME = "Mira Tanaka";

/** 0282 UserCard: everything about someone, or a small card to show under a pointer. */
export function Demo() {
  const chosen = signal("");
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap items-start gap-4">
          <UserCard
            name={NAME}
            bio={u.bio}
            stats={u.stats.split(" | ")}
            values={["12", "1,284", "326"]}
            labels={[u.role, ONLINE, u.location, u.message, u.call]}
            onMessage={() => chosen.set(u.message)}
            onCall={() => chosen.set(u.call)}
          />
          <UserCard name={NAME} labels={[u.role, BUSY, "", u.message]} presence={2} variant="compact" onMessage={() => chosen.set(u.message)} />
        </View>
      </Section>
      <Text class="text-sm text-muted-foreground">{chosen()}</Text>
    </View>
  );
}
