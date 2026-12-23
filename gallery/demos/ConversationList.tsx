import { View } from "nsh";
import { ConversationList } from "ely/shadcn";
import { copy } from "../copy/communication";
import { Section } from "../section";

const c = copy.conversations;
const LABELS = [c.search_placeholder, c.pinned, c.muted_a11y, c.unread_a11y, c.empty];
const NAMES = c.names.split(" | ");
const PREVIEWS = c.previews.split(" | ");
const TIMES = c.times.split(" | ");
const UNREAD = [3, 0, 12, 0, 1, 0];
const MARKS = [1, 0, 0, 2, 3, 0];

/** 0272 ConversationList: search narrows as you type; the opened row turns ink while a vermilion bar grows down its edge. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <ConversationList label={c.label} names={NAMES} previews={PREVIEWS} times={TIMES} unread={UNREAD} marks={MARKS} labels={LABELS} />
          <ConversationList label={c.label} names={NAMES} previews={PREVIEWS} times={TIMES} unread={UNREAD} marks={MARKS} labels={LABELS} variant="dense" />
        </View>
      </Section>
    </View>
  );
}
