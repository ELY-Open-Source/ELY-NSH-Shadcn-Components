import { signal, View } from "nsh";
import { TerminalView } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const t = copy.terminal;
const LABELS = [t.clear_a11y, t.copy_a11y, t.connected, t.disconnected];
const PROMPT = "\x1b[32macme-web\x1b[0m $ ";
const DEPLOY = [
  `${PROMPT}ely deploy --prod`,
  "Building acme-web on branch main (4f2a91c)",
  "\x1b[32m✓\x1b[0m Compiled in 8.4s",
  "\x1b[32m✓\x1b[0m 42 static routes, 6 functions",
  "\x1b[33m!\x1b[0m DATABASE_URL is not set for previews",
  "\x1b[32m✓\x1b[0m Ready at https://acme.com",
];

/** 0268 TerminalView: what is typed goes to the app on Return, which answers with more lines. */
export function Demo() {
  const [panel, bare] = [signal(DEPLOY), signal(DEPLOY)];
  const answer = (lines: typeof panel, command: string) => lines.set([...lines(), `${PROMPT}${command}`, `ely: ${command || "help"}: 0 changes`]);
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <TerminalView label={t.label} prompt={PROMPT} lines={panel()} connected labels={LABELS} size="small" onCommand={({ command }) => answer(panel, command)} />
      </Section>
      <Section title={copy.looks.bare}>
        <TerminalView label={t.label} prompt={PROMPT} lines={bare()} connected labels={LABELS} variant="bare" size="small" onCommand={({ command }) => answer(bare, command)} />
      </Section>
      <Section title={copy.sections.states}>
        <TerminalView label={t.label} prompt={PROMPT} lines={DEPLOY} labels={LABELS} size="small" />
      </Section>
    </View>
  );
}
