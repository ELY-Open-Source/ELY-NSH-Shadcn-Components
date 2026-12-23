import { View } from "nsh";
import { MessageBubble } from "ely/shadcn";
import { copy, fill } from "../copy/communication";
import { Section } from "../section";

const c = copy.chat;
const MESSAGES = c.messages.split(" | ");
const STATUSES = c.statuses.split(" | ");
const [JONAS, DEVON] = ["Jonas Lind", "Devon Chen"];

/** 0270 MessageBubble: messages from others and own ones with how far they got, and a notice from the system. */
export function Demo() {
  return (
    <View class="w-full max-w-lg gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-3">
          <MessageBubble text={MESSAGES[0]} author={JONAS} time="09:41" />
          <MessageBubble text={MESSAGES[1]} time="09:42" statuses={STATUSES} status={3} variant="outgoing" />
          <MessageBubble text={fill(c.system, { name: JONAS })} variant="system" />
          <MessageBubble text={MESSAGES[2]} author={DEVON} time="09:44" />
          <MessageBubble text={MESSAGES[3]} time="09:45" statuses={STATUSES} status={2} variant="outgoing" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-3">
          <MessageBubble text={MESSAGES[4]} time="09:47" size="small" />
          <MessageBubble text={MESSAGES[5]} time="09:48" />
          <MessageBubble text={MESSAGES[6]} time="09:50" size="large" />
        </View>
      </Section>
    </View>
  );
}
