import { host, View } from "nsh";
import { Button, SegmentedControl, Slider } from "ely/shadcn";
import { stages } from "../copy/stages";

const words = stages.light;
const GLASSES = [words.flint, words.crown, words.diamond, words.water];

/** What the controls set, as the page around takes it. */
export type Light = { angle?: number; width?: number; glass?: number; pulse?: true };

/** The controls of the website's light, each reporting to the page around. */
export function Demo() {
  const report = (light: Light) => host.available() && host.post("report", light);
  return (
    <View class="gap-5">
      <Slider label={words.angle} value={[6]} range={{ min: -30, max: 40, step: 0.5 }} format="{value}°" onChange={({ value }) => report({ angle: value[0] })} />
      <Slider label={words.width} value={[7]} range={{ min: 1, max: 40, step: 1 }} format="{value} pt" onChange={({ value }) => report({ width: value[0] })} />
      <SegmentedControl label={words.glass} items={GLASSES} onChange={({ index }) => report({ glass: index })} />
      <View class="items-start">
        <Button label={words.pulse} icon="flash" variant="outline" size="small" onPress={() => report({ pulse: true })} />
      </View>
    </View>
  );
}
