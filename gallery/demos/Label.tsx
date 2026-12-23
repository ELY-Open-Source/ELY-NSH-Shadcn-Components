import { View } from "nsh";
import { Input } from "nsh/base";
import { Label } from "ely/shadcn";
import { copy } from "../copy/typography";
import { Section } from "../section";

const BOX = "h-9 rounded-md border border-input px-3 text-sm text-foreground focus:border-ring focus:ring-[3px] focus:ring-ring/50 pointer-coarse:h-11";

/** 0061 Label: over a field of the app's own: required, with a unit, or locked. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-xs gap-6">
          <View class="gap-2">
            <Label text={copy.label.name} required={copy.label.required} />
            <Input accessibilityLabel={copy.label.name} defaultValue="acme-web" class={BOX} />
          </View>
          <View class="gap-2">
            <Label text={copy.label.memory} note={copy.label.unit} />
            <Input accessibilityLabel={copy.label.memory} defaultValue="1024" class={BOX} />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-full max-w-xs gap-2">
          <Label text={copy.label.region} disabled />
          <Input accessibilityLabel={copy.label.region} value="iad1" readonly class={`${BOX} opacity-50`} />
        </View>
      </Section>
    </View>
  );
}
