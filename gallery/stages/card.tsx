import { signal, View } from "nsh";
import { Button, Card, Select, Slider, Switch, TextField } from "ely/shadcn";
import { stages } from "../copy/stages";

const words = stages.card;
const REGIONS = words.regions.split(" | ").map((title) => ({ value: title, title }));
const SAVED = { name: "acme-web", region: REGIONS[0].value, memory: 1024, auto: true, protect: false };

/** The settings of a project: the card the website takes apart into its layers and shows in every theme. */
export function Demo() {
  const saved = signal(SAVED);
  const form = signal(SAVED);
  const change = (part: Partial<typeof SAVED>) => form.set({ ...form(), ...part });
  const same = () => (Object.keys(SAVED) as (keyof typeof SAVED)[]).every((key) => form()[key] === saved()[key]);
  return (
    <Card title={words.title} meta={words.badge}>
      <View class="gap-6">
        <View class="flex-row gap-4">
          <View class="flex-1">
            <TextField label={words.name} value={form().name} onChange={({ value }) => change({ name: value })} />
          </View>
          <View class="flex-1">
            <Select label={words.region} items={REGIONS} value={form().region} onChange={({ value }) => change({ region: value })} />
          </View>
        </View>
        <Slider label={words.memory} value={[form().memory]} range={{ min: 128, max: 3072, step: 128 }} format="{value} MB" onChange={({ value }) => change({ memory: value[0] })} />
        <Switch label={words.auto} hint={words.auto_hint} variant="row" checked={form().auto} onChange={({ value }) => change({ auto: value })} />
        <Switch label={words.protect} hint={words.protect_hint} variant="row" checked={form().protect} onChange={({ value }) => change({ protect: value })} />
        <View class="flex-row justify-end gap-2">
          <Button label={words.reset} variant="outline" disabled={same()} onPress={() => form.set(saved())} />
          <Button label={words.save} disabled={same()} onPress={() => saved.set(form())} />
        </View>
      </View>
    </Card>
  );
}
