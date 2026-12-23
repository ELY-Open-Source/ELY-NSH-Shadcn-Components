import { View } from "nsh";
import { HoverCard } from "ely/shadcn";
import { copy } from "../copy/overlays";
import { Section } from "../section";

const STATS = copy.hovercard.stats.split(" | ").map((stat) => stat.split(" / "));

/** 0187 HoverCard: point at the name; its rule draws solid and the readouts rise in one after another. */
export function Demo() {
  const card = (variant?: "compact") => (
    <HoverCard trigger={copy.hovercard.trigger} title={copy.hovercard.title} subtitle={copy.hovercard.subtitle} body={copy.hovercard.body} values={STATS.map((stat) => stat[0])} labels={STATS.map((stat) => stat[1])} variant={variant} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">
          {card()}
          {card("compact")}
        </View>
      </Section>
    </View>
  );
}
