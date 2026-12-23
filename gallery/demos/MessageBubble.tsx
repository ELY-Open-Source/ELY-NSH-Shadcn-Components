import { View } from "nsh";
import { MessageBubble } from "ely/shadcn";
import { copy } from "../copy/communication";
import { Section } from "../section";

const c = copy.chat;
const MESSAGES = c.messages.split(" | ");
const AUTHORS = c.authors.split(" | ");
const TIMES = c.times.split(" | ");
const STATUSES = c.statuses.split(" | ");

/** 0270 MessageBubble: a bubble grows out of its corner tab; the second tick slides in on delivery and both turn vermilion once read. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-3">
          <MessageBubble text={MESSAGES[0]} author={AUTHORS[0]} time={TIMES[0]} />
          <MessageBubble text={MESSAGES[1]} time={TIMES[1]} statuses={STATUSES} status={3} variant="outgoing" />
          <MessageBubble text={c.system} variant="system" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-3">
          <MessageBubble text={MESSAGES[2]} author={AUTHORS[2]} time={TIMES[2]} size="small" />
          <MessageBubble text={MESSAGES[3]} time={TIMES[3]} statuses={STATUSES} status={2} variant="outgoing" size="large" />
        </View>
      </Section>
    </View>
  );
}
