import { View } from "nsh";
import { ConversationList } from "ely/shadcn";
import { copy } from "../copy/communication";
import { Section } from "../section";

const c = copy.conversations;
const LABELS = [c.search_placeholder, c.pinned, c.muted_a11y, c.unread_a11y, c.empty];
const NAMES = [...c.names.split(" | "), "Devon Chen", "Ravi Patel", "Claire Vogel"];
const PREVIEWS = c.previews.split(" | ");
const TIMES = ["09:51", "09:14", "08:40", c.yesterday, c.yesterday];
const UNREAD = [3, 0, 1, 0, 0];
const MARKS = [1, 2, 0, 0, 0];

/** 0272 ConversationList: type to narrow it, press one to open it. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap items-start gap-4">
          <View class="w-full max-w-sm">
            <ConversationList label={c.label} names={NAMES} previews={PREVIEWS} times={TIMES} unread={UNREAD} marks={MARKS} labels={LABELS} />
          </View>
          <View class="w-full max-w-64">
            <ConversationList label={c.label} names={NAMES} previews={PREVIEWS} times={TIMES} unread={UNREAD} marks={MARKS} labels={LABELS} variant="compact" />
          </View>
        </View>
      </Section>
    </View>
  );
}
