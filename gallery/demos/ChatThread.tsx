import { View, signal } from "nsh";
import { Button, ChatThread } from "ely/shadcn";
import { copy } from "../copy/communication";
import { Section } from "../section";

const c = copy.chat;
const LABELS = [c.day, ...c.statuses.split(" | "), c.new_pill, c.jump_a11y];
const AUTHORS = c.authors.split(" | ");
const MESSAGES = c.messages.split(" | ");
const TIMES = c.times.split(" | ");

/** 0269 ChatThread: own messages sit right in ink; read back and new ones gather in a vermilion pill that carries you down. */
export function Demo() {
  const count = signal(5);
  const more = () => count.set(count() >= MESSAGES.length ? 5 : count() + 1);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <ChatThread label={c.label} authors={AUTHORS.slice(0, count())} messages={MESSAGES.slice(0, count())} times={TIMES.slice(0, count())} me={AUTHORS[1]} labels={LABELS} />
          <Button label={copy.composer.send} variant="primary" onPress={more} />
          <ChatThread label={c.label} authors={[...AUTHORS, ""]} messages={[...MESSAGES, c.system]} times={[...TIMES, TIMES[7]]} me={AUTHORS[1]} labels={LABELS} variant="log" size="small" />
        </View>
      </Section>
    </View>
  );
}
