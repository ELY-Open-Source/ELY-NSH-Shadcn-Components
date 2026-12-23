import { signal, Text, View } from "nsh";
import { Knob } from "ely/shadcn";
import { copy } from "../copy/controls";
import { Section } from "../section";

type Size = "small" | "default" | "large";

/** A knob over its name and value. */
function Labeled(props: { label: string; value: number; min?: number; max?: number; step?: number; variant?: "filled"; size?: Size; disabled?: boolean }) {
  const value = signal(props.value);
  return (
    <View class="items-center gap-1">
      <Knob
        label={props.label}
        value={value()}
        min={props.min}
        max={props.max}
        step={props.step}
        variant={props.variant}
        size={props.size}
        disabled={props.disabled}
        onChange={({ value: v }) => value.set(v)}
      />
      <Text class="text-sm font-medium text-foreground">{props.label}</Text>
      <Text class="text-sm tabular-nums text-muted-foreground">{props.step ? String(value()) : value().toFixed(2)}</Text>
    </View>
  );
}

/** 0301 Knob: drag up or down, or focus and use the arrow keys. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-8">
          <Labeled label={copy.knob.cutoff} value={0.7} />
          <Labeled label={copy.knob.reso} value={0.35} />
          <Labeled label={copy.knobs.octave} value={1} min={-3} max={3} step={1} />
          <Labeled label={copy.knob.gain} value={0.8} variant="filled" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-8">
          <Labeled label={copy.size.small} value={0.5} size="small" />
          <Labeled label={copy.size.default} value={0.5} />
          <Labeled label={copy.size.large} value={0.5} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="flex-row flex-wrap gap-8">
          <Labeled label={copy.knobs.drive} value={0.6} disabled />
          <Labeled label={copy.knob.gain} value={0.6} variant="filled" disabled />
        </View>
      </Section>
    </View>
  );
}
