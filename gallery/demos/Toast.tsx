import { signal, View } from "nsh";
import { Button, Toast } from "ely/shadcn";
import { copy } from "../copy/feedback";
import { Section } from "../section";

/** 0082 Toast: save raises a notice at the bottom right; its rule drains, then it fades out; the snack look is the 0193 Snackbar. */
export function Demo() {
  const open = signal(false);
  const outline = signal(false);
  const snack = signal(false);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-3">
          <Button label={copy.toast.trigger} variant="primary" onPress={() => open.set(true)} />
          <Button label={copy.toast.trigger} variant="outline" onPress={() => outline.set(true)} />
          <Button label={copy.snackbar.trigger} variant="outline" onPress={() => snack.set(true)} />
        </View>
      </Section>
      <Toast open={open()} title={copy.toast.title} body={copy.toast.body} action={copy.toast.action} dismiss={copy.toast.dismiss} onClose={() => open.set(false)} />
      <Toast open={outline()} title={copy.toast.title} body={copy.toast.body} dismiss={copy.toast.dismiss} variant="outline" onClose={() => outline.set(false)} />
      <Toast open={snack()} title={copy.snackbar.message} action={copy.snackbar.action} variant="snack" onClose={() => snack.set(false)} />
    </View>
  );
}
