import { View } from "nsh";
import { JsonViewer } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const DEPLOYMENT = JSON.stringify({
  id: "dpl_9Kx2Tq",
  target: "production",
  ready: true,
  build: { seconds: 42, cache: true },
  domains: ["acme.dev", "www.acme.dev"],
  error: null,
});

/** 0160 JsonViewer: press an object or a list to fold it; the button copies the whole document. */
export function Demo() {
  const words = { expand: copy.json.expand_a11y, collapse: copy.json.collapse_a11y, copy: copy.json.copy, copied: copy.json.copied };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-lg gap-6">
          <JsonViewer {...words} label="deployment.json" source={DEPLOYMENT} />
          <JsonViewer {...words} label="deployment.json" source={DEPLOYMENT} variant="text" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-full max-w-lg">
          <JsonViewer {...words} label="deployment.json" source='{ "id": "dpl_9Kx2Tq", "target": }' />
        </View>
      </Section>
    </View>
  );
}
