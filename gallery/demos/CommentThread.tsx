import { signal, View } from "nsh";
import { CommentThread } from "ely/shadcn";
import { copy } from "../copy/communication";
import { Section } from "../section";

const c = copy.comments;
const LABELS = [c.reply, c.resolve, c.resolved, c.reopen, c.reply_placeholder, c.more];
const AUTHORS = ["Mira Tanaka", "Jonas Lind", "Claire Vogel", "Ravi Patel", "Devon Chen"];
const COMMENTS = c.comments.split(" | ");
const TIMES = c.times.split(" | ");

/** 0274 CommentThread: reply to it, resolve it, open it again; older replies fold behind their number. */
export function Demo() {
  const replies = signal<string[]>([]);
  const notes = signal<string[]>([]);
  return (
    <View class="w-full max-w-xl gap-8">
      <Section title={copy.sections.variants}>
        <CommentThread
          label={c.label}
          authors={[...AUTHORS, ...replies().map(() => AUTHORS[0])]}
          comments={[...COMMENTS, ...replies()]}
          times={[...TIMES, ...replies().map(() => c.now)]}
          labels={LABELS}
          onReply={({ value }) => replies.set([...replies(), value])}
        />
      </Section>
      <Section title={copy.looks.margin}>
        <CommentThread
          label={c.label}
          authors={[...AUTHORS.slice(2, 4), ...notes().map(() => AUTHORS[0])]}
          comments={[...COMMENTS.slice(2, 4), ...notes()]}
          times={[...TIMES.slice(2, 4), ...notes().map(() => c.now)]}
          labels={LABELS}
          variant="margin"
          onReply={({ value }) => notes.set([...notes(), value])}
        />
      </Section>
    </View>
  );
}
