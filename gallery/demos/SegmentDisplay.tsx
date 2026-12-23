import { cleanup, type JSX, signal, Text, View } from "nsh";
import { SegmentDisplay } from "ely/shadcn";
import { copy } from "../copy/displays";
import { Section } from "../section";

const s = copy.segdisplay;
const [KHZ, MS] = s.units.split(" | ");
const DELAYS = [250, 375, 500, 125];

/** A display under its name. */
function Named(props: { name: string; children: JSX.Element }) {
  return (
    <View class="gap-2">
      <Text class="text-sm font-medium text-foreground">{props.name}</Text>
      {props.children}
    </View>
  );
}

/** 0317 SegmentDisplay: a short reading stands at the right, over the ghosts of the digits it leaves unlit. */
export function Demo() {
  const beat = signal(0);
  const timer = setInterval(() => beat.set((beat() + 1) % DELAYS.length), 1600);
  cleanup(() => clearInterval(timer));
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-8">
          <Named name={s.rate}>
            <SegmentDisplay label={s.rate} value="48.000" unit={KHZ} />
          </Named>
          <Named name={s.delay}>
            <SegmentDisplay label={s.delay} value={String(DELAYS[beat()])} unit={MS} places={4} variant="filled" />
          </Named>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-6">
          <Named name={copy.size.small}>
            <SegmentDisplay label={s.rate} value="44.100" unit={KHZ} size="small" />
          </Named>
          <Named name={copy.size.default}>
            <SegmentDisplay label={s.rate} value="44.100" unit={KHZ} />
          </Named>
          <Named name={copy.size.large}>
            <SegmentDisplay label={s.rate} value="44.100" unit={KHZ} size="large" />
          </Named>
        </View>
      </Section>
    </View>
  );
}
