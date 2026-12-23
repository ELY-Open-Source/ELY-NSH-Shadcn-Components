import { signal, Text, View } from "nsh";
import { Button, ShareSheet } from "ely/shadcn";
import { copy } from "../copy/communication";
import { Section } from "../section";

const s = copy.share;
const LABELS = [s.copied, s.access_label, ...s.access.split(" | "), s.close_a11y];
const TARGETS = s.targets.split(" | ");
const LINK = "https://acme-web-git-checkout.example.app";

/** 0277 ShareSheet: in place, or a sheet from the bottom. */
export function Demo() {
  const open = signal(false);
  const chosen = signal("");
  const share = ({ index }: { index: number }) => chosen.set(TARGETS[index]);
  return (
    <View class="gap-8">
      <Section title={copy.looks.card}>
        <View class="w-full max-w-md">
          <ShareSheet title={s.title} targets={TARGETS} link={LINK} labels={LABELS} variant="inline" onShare={share} />
        </View>
      </Section>
      <Section title={copy.looks.sheet}>
        <View class="flex-row items-center gap-4">
          <Button label={s.open} variant="outline" onPress={() => open.set(true)} />
          <Text class="text-sm text-muted-foreground">{chosen()}</Text>
        </View>
      </Section>
      <ShareSheet title={s.title} open={open()} targets={TARGETS} link={LINK} labels={LABELS} onShare={share} onClose={() => open.set(false)} />
    </View>
  );
}
