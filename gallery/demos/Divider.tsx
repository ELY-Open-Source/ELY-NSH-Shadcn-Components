import { signal, Text, View } from "nsh";
import { Divider, LoadingButton } from "ely/shadcn";
import { copy } from "../copy/layout";
import { Section } from "../section";

const LINKS = copy.divider.links.split(" | ");
const WORK_MS = 2500;

/** 0103 Divider: across between sections, down between links, and with a label between two ways to go on. */
export function Demo() {
  const way = signal("");
  let timer: ReturnType<typeof setTimeout> | undefined;
  const take = (label: string) => {
    clearTimeout(timer);
    way.set(label);
    timer = setTimeout(() => way.set(""), WORK_MS);
  };
  const go = (label: string) => ({ label, loading: way() === label, onPress: () => take(label) });
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-12">
          <View class="w-full max-w-xs gap-4">
            <View class="gap-1">
              <Text class="text-sm font-medium text-foreground">acme-web</Text>
              <Text class="text-sm text-muted-foreground">{copy.divider.body}</Text>
            </View>
            <Divider />
            <View class="flex-row items-center gap-4">
              <Text class="text-sm text-foreground">{LINKS[0]}</Text>
              <Divider variant="vertical" />
              <Text class="text-sm text-foreground">{LINKS[1]}</Text>
              <Divider variant="vertical" />
              <Text class="text-sm text-foreground">{LINKS[2]}</Text>
            </View>
          </View>
          <View class="w-full max-w-xs gap-4">
            <LoadingButton {...go(copy.divider.github)} variant="outline" />
            <Divider label={copy.divider.or} />
            <LoadingButton {...go(copy.divider.email)} />
          </View>
        </View>
      </Section>
    </View>
  );
}
