import { signal, Text, View } from "nsh";
import { Composer } from "ely/shadcn";
import { copy } from "../copy/communication";
import { Section } from "../section";

const c = copy.composer;
const LABELS = [c.send_a11y, c.attach_a11y, c.emoji_a11y, c.count, c.send];

/** 0271 Composer: one row, or a card for longer messages with a limit; Return sends on desktops. */
export function Demo() {
  const sent = signal("");
  const draft = signal("");
  const emoji = () => draft.set(`${draft()}\u{1F44D}`);
  return (
    <View class="w-full max-w-xl gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <Composer label={c.label} value={draft()} placeholder={c.placeholder} labels={LABELS} onChange={({ value }) => draft.set(value)} onSend={({ value }) => sent.set(value)} onEmoji={emoji} />
          <Composer label={c.label} placeholder={c.placeholder} max={80} labels={[c.send_a11y, "", "", c.count, c.send]} variant="card" onSend={({ value }) => sent.set(value)} />
          <Text class="text-sm text-muted-foreground">{sent()}</Text>
        </View>
      </Section>
    </View>
  );
}
