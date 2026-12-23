import { signal, Text, View } from "nsh";
import { Knob } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy, fill } from "../copy/controls";
import { Section } from "../section";

/** A knob with its readout below. */
function Labeled(props: { label: string; variant?: "outline" | "inverse"; size?: "small" | "default" | "large"; disabled?: boolean }) {
  const value = signal(0.5);
  return (
    <View class="items-center gap-2">
      <Knob
        label={props.label}
        value={value()}
        variant={props.variant}
        size={props.size}
        disabled={props.disabled}
        onChange={({ value: v }) => value.set(v)}
      />
      <Text class="font-mono text-xs text-foreground">{fill(copy.knob.readout, { label: props.label, value: value().toFixed(2) })}</Text>
    </View>
  );
}

/** 0301 Knob: drag up or down, or focus and use the arrow keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <HStack>
          <Labeled label={copy.knob.gain} />
          <Labeled label={copy.knob.reso} variant="inverse" />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <Labeled label={copy.knob.cutoff} size="small" />
          <Labeled label={copy.knob.cutoff} />
          <Labeled label={copy.knob.cutoff} size="large" />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <HStack>
          <Labeled label={copy.knob.gain} disabled />
        </HStack>
      </Section>
    </View>
  );
}
