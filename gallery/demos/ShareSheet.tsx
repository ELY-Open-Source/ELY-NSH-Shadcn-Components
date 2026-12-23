import { View, signal } from "nsh";
import { Button, ShareSheet } from "ely/shadcn";
import { copy } from "../copy/communication";
import { Section } from "../section";

const s = copy.share;
const LABELS = [s.copied, s.access_label, ...s.access.split(" | "), s.close_a11y];
const TARGETS = s.targets.split(" | ");

/** 0277 ShareSheet: the target keys rise in turn; a copy wipes LINK COPIED across the link. */
export function Demo() {
  const open = signal(false);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4 items-start">
          <Button label={s.title} variant="primary" onPress={() => open.set(true)} />
          <ShareSheet title={s.title} targets={TARGETS} link={s.link} labels={LABELS} variant="inline" />
        </View>
      </Section>
      <ShareSheet title={s.title} open={open()} targets={TARGETS} link={s.link} labels={LABELS} onClose={() => open.set(false)} />
    </View>
  );
}
