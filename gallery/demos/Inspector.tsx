import { View } from "nsh";
import { Inspector } from "ely/shadcn";
import { copy } from "../copy/desktop";
import { Section } from "../section";

const SECTIONS = copy.inspector.sections.split(" | ");
const FIELDS = copy.inspector.fields.split(" | ");
const VALUES = ["checkout", "Node.js 22", "iad1", "index.handler", "1024 MB", "60 s", "443", copy.inspector.access];

/** 0289 Inspector: press a section to fold it, a field to edit it. */
export function Demo() {
  const selected = { label: copy.inspector.label, sections: SECTIONS, counts: [4, 2, 2], fields: FIELDS, values: VALUES };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-8">
          <Inspector {...selected} />
          <View class="w-full max-w-80">
            <Inspector {...selected} variant="flush" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <Inspector label={copy.inspector.label} empty={copy.inspector.empty} />
      </Section>
    </View>
  );
}
