import { cleanup, signal, View } from "nsh";
import { MonoReadout } from "ely/shadcn";
import { copy } from "../copy/typography";
import { Section } from "../section";

const EVERY_MS = 2000;

/** 0072 MonoReadout: live readings whose windows keep their width while the digits roll. */
export function Demo() {
  const load = signal(0.4);
  const timer = setInterval(() => load.set(Math.random()), EVERY_MS);
  cleanup(() => clearInterval(timer));
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-4">
          <MonoReadout label={copy.readout.requests} value={(80 + load() * 1200).toFixed(0)} unit={copy.readout.rate} places={4} />
          <MonoReadout label={copy.readout.latency} value={(12 + load() * 140).toFixed(1)} unit={copy.readout.ms} places={4} />
          <MonoReadout label={copy.readout.memory} value={(256 + load() * 700).toFixed(1)} unit={copy.readout.mb} places={5} variant="outline" />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-end gap-4">
          <MonoReadout label={copy.readout.latency} value="38.4" unit={copy.readout.ms} places={3} size="small" />
          <MonoReadout label={copy.readout.latency} value="38.4" unit={copy.readout.ms} places={3} />
          <MonoReadout label={copy.readout.latency} value="38.4" unit={copy.readout.ms} places={3} size="large" />
        </View>
      </Section>
    </View>
  );
}
