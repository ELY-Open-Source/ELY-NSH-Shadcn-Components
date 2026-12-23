import { signal, View } from "nsh";
import { Button, Toast } from "ely/shadcn";
import { copy } from "../copy/feedback";
import { Section } from "../section";

const KINDS = [
  { name: copy.toast.default, toast: { title: copy.toast.queued_title, body: copy.toast.queued_body } },
  { name: copy.toast.info, toast: { title: copy.toast.invite_title, body: copy.toast.invite_body, variant: "info" } },
  { name: copy.toast.success, toast: { title: copy.toast.ready_title, body: copy.toast.ready_body, action: copy.toast.visit, variant: "success" } },
  { name: copy.toast.warning, toast: { title: copy.toast.variable_title, body: copy.toast.variable_body, variant: "warning" } },
  { name: copy.toast.error, toast: { title: copy.toast.failed_title, body: copy.toast.failed_body, action: copy.toast.logs, variant: "destructive" } },
  { name: copy.snackbar.trigger, toast: { title: copy.snackbar.message, action: copy.snackbar.action, variant: "snack" } },
] as const;

type Raised = { id: number; toast: (typeof KINDS)[number]["toast"] };

/** 0082 Toast, with 0193 Snackbar as its snack variant: each press raises one more; a stack fans out under the pointer. */
export function Demo() {
  const raised = signal<Raised[]>([]);
  let next = 0;
  const raise = (toast: Raised["toast"]) => raised.set([...raised(), { id: next++, toast }]);
  const drop = (id: number) => raised.set(raised().filter((entry) => entry.id !== id));
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-2">
          {KINDS.map(({ name, toast }) => (
            <Button label={name} variant="outline" onPress={() => raise(toast)} />
          ))}
        </View>
      </Section>
      <Each of={raised()} key={({ id }) => id}>
        {(entry) => <Toast open {...entry().toast} dismiss={copy.toast.dismiss} onClose={() => drop(entry().id)} />}
      </Each>
    </View>
  );
}
