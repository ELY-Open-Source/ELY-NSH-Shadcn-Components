import { Text, View } from "nsh";
import { HoverCard } from "ely/shadcn";
import { copy } from "../copy/overlays";
import { Section } from "../section";

const PERSON = "Mia Chen";
const PROJECT = "acme-web";
const STATS = copy.hovercard.project_stats.split(" | ").map((stat) => stat.split(" / "));

/** 0187 HoverCard: who deployed which project, each name with a card behind it. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap items-center gap-1">
          <Text class="text-sm text-muted-foreground">{copy.hovercard.by}</Text>
          <HoverCard trigger={PERSON} title={PERSON} subtitle={copy.hovercard.person_subtitle} variant="compact" />
          <Text class="text-sm text-muted-foreground">{copy.hovercard.to}</Text>
          <HoverCard
            trigger={PROJECT}
            title={PROJECT}
            subtitle={copy.hovercard.project_subtitle}
            body={copy.hovercard.project_body}
            values={STATS.map(([value]) => value)}
            labels={STATS.map(([, label]) => label)}
          />
        </View>
      </Section>
    </View>
  );
}
