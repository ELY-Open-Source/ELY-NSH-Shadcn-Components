import { signal, View } from "nsh";
import { AlertDialog, Button } from "ely/shadcn";
import { copy, fill } from "../copy/overlays";
import { Section } from "../section";

const PRESET = "DRUM BUS";

/** 0182 AlertDialog: the panel drops in; the danger look runs its hazard ladder and answers only by its keys or Escape. */
export function Demo() {
  const open = signal(false);
  const danger = signal(false);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-3">
          <Button label={copy.alertdialog.open} variant="default" onPress={() => open.set(true)} />
          <Button label={copy.alertdialog.danger_confirm} variant="default" onPress={() => danger.set(true)} />
        </View>
      </Section>
      <AlertDialog open={open()} title={copy.alertdialog.title} body={fill(copy.alertdialog.body, { name: PRESET })} confirm={copy.alertdialog.confirm} cancel={copy.alertdialog.cancel} onConfirm={() => open.set(false)} onCancel={() => open.set(false)} />
      <AlertDialog open={danger()} title={copy.alertdialog.danger_title} body={copy.alertdialog.danger_body} confirm={copy.alertdialog.danger_confirm} cancel={copy.alertdialog.cancel} variant="danger" onConfirm={() => danger.set(false)} onCancel={() => danger.set(false)} />
    </View>
  );
}
