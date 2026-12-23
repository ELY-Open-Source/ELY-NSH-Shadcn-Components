import { View } from "nsh";
import { DiffViewer } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const BEFORE = [
  "{",
  '  "framework": "nextjs",',
  '  "regions": ["iad1"],',
  '  "functions": {',
  '    "memory": 1024,',
  '    "maxDuration": 10',
  "  },",
  '  "cleanUrls": true',
  "}",
];
const AFTER = [
  "{",
  '  "framework": "nextjs",',
  '  "regions": ["iad1", "fra1"],',
  '  "functions": {',
  '    "memory": 1024,',
  '    "maxDuration": 60,',
  '    "runtime": "nodejs22"',
  "  },",
  '  "cleanUrls": true',
  "}",
];

/** 0159 DiffViewer: two versions side by side or in one column; the switch goes from one to the other. */
export function Demo() {
  const changes = {
    label: copy.diff.label,
    titles: ["main", "feat/regions"],
    before: BEFORE,
    after: AFTER,
    counts: [copy.diff.added, copy.diff.removed],
    modes: [copy.diff.split, copy.diff.unified],
  };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <DiffViewer {...changes} />
          <DiffViewer {...changes} variant="unified" />
        </View>
      </Section>
    </View>
  );
}
