import { Text, View } from "nsh";
import { Caption } from "ely/shadcn";
import { copy } from "../copy/typography";
import { Section } from "../section";

const REGIONS = [
  { name: "iad1", ms: 84 },
  { name: "fra1", ms: 112 },
  { name: "sin1", ms: 168 },
  { name: "syd1", ms: 196 },
];
const MOST_MS = 200;

/** 0062 Caption: the line under a figure, or a note about what stands above it. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-md gap-8">
          <View class="gap-3">
            <View class="flex-row gap-4 rounded-lg border border-border p-4">
              {REGIONS.map(({ name, ms }) => (
                <View class="flex-1 items-center gap-2">
                  <View class="h-24 w-full justify-end">
                    <View class="rounded-sm bg-primary" style={{ height: `${(ms / MOST_MS) * 100}%` }} />
                  </View>
                  <Text class="text-xs tabular-nums text-foreground">{`${ms} ms`}</Text>
                  <Text class="text-xs text-muted-foreground">{name}</Text>
                </View>
              ))}
            </View>
            <Caption text={copy.caption.text} index={copy.caption.index} />
          </View>
          <Caption text={copy.caption.note} variant="note" />
        </View>
      </Section>
    </View>
  );
}
