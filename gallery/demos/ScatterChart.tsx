import { View } from "nsh";
import { ScatterChart } from "ely/shadcn";
import { copy } from "../copy/charts";
import { Section } from "../section";

/** `[framework, bundle in KB, build in seconds]`. */
const BUILDS = [
  [0, 62, 14], [0, 88, 22], [0, 104, 17], [0, 131, 26], [0, 148, 21], [0, 176, 33], [0, 193, 24], [0, 214, 31], [0, 238, 38], [0, 251, 27],
  [0, 279, 41], [0, 302, 34], [0, 336, 45], [0, 358, 37], [0, 391, 52], [0, 424, 43], [0, 468, 57],
  [1, 74, 28], [1, 97, 39], [1, 122, 34], [1, 139, 47], [1, 167, 42], [1, 182, 58], [1, 209, 49], [1, 233, 64], [1, 262, 61], [1, 288, 78],
  [1, 311, 66], [1, 347, 84], [1, 372, 91], [1, 405, 79], [1, 441, 102], [1, 476, 96],
];
/** `[0, memory in MB, duration in ms, calls]`. */
const FUNCTIONS = [
  [0, 128, 940, 320],
  [0, 256, 610, 1850],
  [0, 384, 520, 760],
  [0, 512, 390, 4200],
  [0, 768, 310, 2600],
  [0, 1024, 240, 6100],
  [0, 1536, 260, 900],
  [0, 2048, 170, 3400],
  [0, 3008, 150, 1200],
];

/** 0217 ScatterChart, with 0218 BubbleChart as its bubble variant. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.scatterchart.scatter}>
        <View class="w-full max-w-xl">
          <ScatterChart label={copy.scatterchart.builds} series={copy.scatterchart.frameworks.split(" | ")} points={BUILDS} units={["KB", "s"]} />
        </View>
      </Section>
      <Section title={copy.scatterchart.bubble}>
        <View class="w-full max-w-xl">
          <ScatterChart label={copy.scatterchart.functions} points={FUNCTIONS} units={["MB", "ms", copy.scatterchart.calls]} variant="bubble" />
        </View>
      </Section>
    </View>
  );
}
