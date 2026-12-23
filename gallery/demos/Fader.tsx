import { signal, Text, View } from "nsh";
import { Fader } from "ely/shadcn";
import { copy, fill } from "../copy/controls";
import { Section } from "../section";

const CHANNELS = copy.fader.channels.split(" | ");
const LEVELS = [-6, -10.5, -18, -4, -22, 0];

/** A channel's fader from -48 to 6 dB, its name and level under it. */
function Channel(props: { name: string; level: number; variant?: "filled"; size?: "small" | "default" | "large"; disabled?: boolean }) {
  const level = signal(props.level);
  return (
    <View class="w-16 items-center gap-1">
      <Fader label={props.name} value={level()} min={-48} max={6} step={0.5} variant={props.variant} size={props.size} disabled={props.disabled} onChange={({ value }) => level.set(value)} />
      <Text class="mt-1 text-sm font-medium text-foreground">{props.name}</Text>
      <Text class="text-xs tabular-nums text-muted-foreground">{fill(copy.fader.readout, { value: level().toFixed(1).replace("-", "−") })}</Text>
    </View>
  );
}

/** 0305 Fader: drag the cap, or focus it and use the arrow keys. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-2">
          {CHANNELS.map((name, i) => (
            <Channel name={name} level={LEVELS[i]} variant={i === CHANNELS.length - 1 ? "filled" : undefined} />
          ))}
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-2">
          <Channel name={copy.size.small} level={-12} size="small" />
          <Channel name={copy.size.default} level={-12} />
          <Channel name={copy.size.large} level={-12} size="large" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <Channel name={CHANNELS[0]} level={-12} disabled />
      </Section>
    </View>
  );
}
