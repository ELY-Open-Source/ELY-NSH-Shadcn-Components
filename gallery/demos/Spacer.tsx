import { signal, Text, View } from "nsh";
import { LoadingButton, Spacer } from "ely/shadcn";
import { copy as buttons } from "../copy/buttons";
import { copy } from "../copy/layout";
import { Section } from "../section";

const NAMES = copy.spacer.items.split(" | ");
const USED = ["128 GB", "1.2M", "42 GB"];
const WORK_MS = 2500;

/** 0102 Spacer: it pushes a toolbar's ends apart, or leads from a name to its value. */
export function Demo() {
  const working = signal(false);
  const work = () => {
    working.set(true);
    setTimeout(() => working.set(false), WORK_MS);
  };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-lg gap-6">
          <View class="flex-row items-center rounded-lg border border-border py-2 pl-4 pr-2">
            <Text class="text-sm font-medium text-foreground">{copy.spacer.title}</Text>
            <Spacer />
            <LoadingButton label={working() ? buttons.loading.deploying : copy.spacer.action} loading={working()} size="small" onPress={work} />
          </View>
          <View class="gap-3">
            {NAMES.map((name, i) => (
              <View class="flex-row items-center">
                <Text class="text-sm text-foreground">{name}</Text>
                <Spacer variant="line" />
                <Text class="text-sm tabular-nums text-muted-foreground">{USED[i]}</Text>
              </View>
            ))}
          </View>
        </View>
      </Section>
    </View>
  );
}
