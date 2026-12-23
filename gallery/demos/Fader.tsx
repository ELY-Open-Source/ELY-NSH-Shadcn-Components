import { signal, Text, View } from "nsh";
import { Fader } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy, fill } from "../copy/controls";
import { Section } from "../section";

const CHANNELS = ["01", "02", "03", "04", "05", "06"];

/** A channel fader from -48 to +6 dB with its readout below. */
function Channel(props: { n: string; variant?: "default" | "filled"; size?: "small" | "default" | "large"; disabled?: boolean }) {
  const db = signal(0);
  const label = fill(copy.fader.channel, { n: props.n });
  return (
    <View class="items-center gap-2">
      <Fader
        label={label}
        value={db()}
        min={-48}
        max={6}
        variant={props.variant}
        size={props.size}
        disabled={props.disabled}
        onChange={({ value }) => db.set(value)}
      />
      <Text class="font-mono text-xs text-foreground">{label}</Text>
      <Text class="font-mono text-xs text-muted-foreground">{fill(copy.fader.readout, { value: db().toFixed(1) })}</Text>
    </View>
  );
}

/** 0305 Fader: six channels and a master; drag the cap or use the arrow keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <HStack>
          {CHANNELS.map((n) => (
            <Channel n={n} variant={n === "06" ? "filled" : "default"} />
          ))}
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <Channel n="01" size="small" />
          <Channel n="02" />
          <Channel n="03" size="large" />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <HStack>
          <Channel n="01" disabled />
        </HStack>
      </Section>
    </View>
  );
}
