import { View } from "nsh";
import { FindReplace } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const f = copy.findreplace;
const LABELS = [
  f.find_placeholder,
  f.replace_placeholder,
  f.count,
  f.none,
  f.prev_a11y,
  f.next_a11y,
  f.replace,
  f.replace_all,
  f.case_a11y,
  f.word_a11y,
  f.regex_a11y,
  f.close_a11y,
  f.toggle_a11y,
];

const CONFIG = `name = "acme-web"
region = "iad1"

[build]
command = "pnpm build"
output = "dist"

[functions]
region = "iad1"
memory = 1024

[cache]
region = "fra1"`;

/** 0264 FindReplace: every match is marked, the current one outlined; the chevron opens the replace field. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.replace}>
        <View class="w-full max-w-xl">
          <FindReplace label={f.label} value={CONFIG} query="region" labels={LABELS} variant="replace" size="small" />
        </View>
      </Section>
      <Section title={copy.looks.default}>
        <View class="w-full max-w-xl">
          <FindReplace label={f.label} value={CONFIG} labels={LABELS} />
        </View>
      </Section>
    </View>
  );
}
