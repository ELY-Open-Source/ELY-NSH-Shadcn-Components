import { View, signal } from "nsh";
import { CommentThread } from "ely/shadcn";
import { copy } from "../copy/communication";
import { Section } from "../section";

const c = copy.comments;
const LABELS = [c.reply, c.resolve, c.resolved, c.reopen, c.reply_placeholder, c.more];

/** 0274 CommentThread: replies past two fold behind a count; resolving folds the thread under a RESOLVED stamp. */
export function Demo() {
  const authors = signal(c.authors.split(" | "));
  const comments = signal(c.comments.split(" | "));
  const times = signal(c.times.split(" | "));
  const reply = (text: string) => {
    authors.set([...authors(), authors()[0]]);
    comments.set([...comments(), text]);
    times.set([...times(), times()[times().length - 1]]);
  };
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <CommentThread label={c.label} authors={authors()} comments={comments()} times={times()} labels={LABELS} onReply={({ value }) => reply(value)} />
          <CommentThread label={c.label} authors={authors().slice(0, 2)} comments={comments().slice(0, 2)} times={times().slice(0, 2)} labels={LABELS} variant="margin" />
        </View>
      </Section>
    </View>
  );
}
