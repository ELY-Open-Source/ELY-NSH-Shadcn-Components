import { signal, Text, View } from "nsh";
import { LedRing } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const r = copy.ledring;
const [PAN, VOLUME, WIDTH] = r.names.split(" | ");
const MODES = r.modes.split(" | ");

/** A ring over the name of what it shows. */
function Named(props: { name: string; value: number; mode: number; variant?: "filled"; size?: "small" | "default" | "large" }) {
  const value = signal(props.value);
  return (
    <View class="items-center gap-2">
      <LedRing label={props.name} modes={MODES} value={value()} mode={props.mode} readout={r.readout} variant={props.variant} size={props.size} onChange={({ value: v }) => value.set(v)} />
      <Text class="text-sm font-medium text-foreground">{props.name}</Text>
    </View>
  );
}

/** 0323 LedRing: press it for the next mode, focus it and use the arrow keys to move the value. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-10">
          <Named name={PAN} value={0.64} mode={0} />
          <Named name={VOLUME} value={0.72} mode={1} variant="filled" />
          <Named name={WIDTH} value={0.5} mode={2} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-10">
          <Named name={copy.size.small} value={0.5} mode={1} size="small" />
          <Named name={copy.size.default} value={0.5} mode={1} />
          <Named name={copy.size.large} value={0.5} mode={1} size="large" />
        </View>
      </Section>
    </View>
  );
}
