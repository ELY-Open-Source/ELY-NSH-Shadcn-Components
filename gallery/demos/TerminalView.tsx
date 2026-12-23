import { View } from "nsh";
import { TerminalView } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const t = copy.terminal;
const LABELS = [t.clear_a11y, t.copy_a11y, t.connected, t.disconnected];
const LINES = t.sample.split("\n");

/** 0268 TerminalView: the lamp breathes while linked and a scan line sweeps on connect; a dropped link dims the screen. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <TerminalView label={t.label} prompt={t.prompt} lines={LINES} connected labels={LABELS} />
          <TerminalView label={t.label} prompt={t.prompt} lines={LINES} connected labels={LABELS} variant="bare" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <TerminalView label={t.label} prompt={t.prompt} lines={LINES} labels={LABELS} size="small" />
      </Section>
    </View>
  );
}
