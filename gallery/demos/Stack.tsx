import { Text, View } from "nsh";
import { Stack, Tag } from "ely/shadcn";
import { copy } from "../copy/layout";
import { Section } from "../section";

const ITEMS = copy.boxes.items.split(" | ");
const LOOKS = ["fold", "plain", "row", "column", "grid", "container", "center", "safe"] as const;

/** 0098 Stack, with 0097 Box, 0099 HStack, 0100 VStack, 0101 Grid, 0104 Container, 0105 Center and 0107 SafeArea as its looks: the same six modules laid out each way. */
export function Demo() {
  const cells = () => ITEMS.map((item) => <Tag label={item} variant="outline" />);
  return (
    <View class="gap-6">
      {LOOKS.map((look) => (
        <Section title={look.toUpperCase()}>
          <View class="border border-border min-h-24">
            <Stack variant={look} columns={3}>
              {look === "center" ? <Text class="font-mono text-xs text-foreground">{copy.boxes.center}</Text> : null}
              {look === "container" ? <Text class="font-mono text-xs text-foreground">{copy.boxes.container}</Text> : null}
              {look === "safe" ? <Text class="font-mono text-xs text-foreground">{copy.safe.note}</Text> : null}
              {look === "center" || look === "container" || look === "safe" ? null : cells()}
            </Stack>
          </View>
        </Section>
      ))}
      <Section title={copy.sections.sizes}>
        <View class="gap-3">
          <Stack variant="row" size="small">{cells()}</Stack>
          <Stack variant="row" size="large">{cells()}</Stack>
        </View>
      </Section>
    </View>
  );
}
