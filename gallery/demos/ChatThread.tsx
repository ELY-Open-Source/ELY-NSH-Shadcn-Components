import { signal, View } from "nsh";
import { ChatThread, Composer } from "ely/shadcn";
import { copy, fill } from "../copy/communication";
import { Section } from "../section";

const c = copy.chat;
const w = copy.composer;
const LABELS = [c.day, ...c.statuses.split(" | "), c.new_pill, c.jump_a11y];
const ME = "Mira Tanaka";
const AUTHORS = ["Jonas Lind", "", ME, "Devon Chen", ME, "Jonas Lind", "Jonas Lind"];
const [first, second, third, fourth, fifth, sixth] = c.messages.split(" | ");
const MESSAGES = [first, fill(c.system, { name: "Jonas Lind" }), second, third, fourth, fifth, sixth];
const TIMES = ["09:41", "09:41", "09:42", "09:44", "09:45", "09:47", "09:48"];

/** 0269 ChatThread: write below and the thread follows; scroll back and new messages are counted on the way down. */
export function Demo() {
  const sent = signal<string[]>([]);
  return (
    <View class="w-full max-w-xl gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-3">
          <ChatThread
            label={c.label}
            authors={[...AUTHORS, ...sent().map(() => ME)]}
            messages={[...MESSAGES, ...sent()]}
            times={[...TIMES, ...sent().map(() => copy.comments.now)]}
            me={ME}
            labels={LABELS}
            size="small"
          />
          <Composer label={w.label} placeholder={w.placeholder} labels={[w.send_a11y, "", "", w.count, w.send]} onSend={({ value }) => sent.set([...sent(), value])} />
        </View>
      </Section>
      <Section title={copy.looks.compact}>
        <ChatThread label={c.label} authors={AUTHORS} messages={MESSAGES} times={TIMES} me={ME} labels={LABELS} variant="compact" size="small" />
      </Section>
    </View>
  );
}
