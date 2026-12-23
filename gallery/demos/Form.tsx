import { signal, View } from "nsh";
import { Form, Select, TextField } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const RATES = copy.form.rate_options.split(" | ").map((title) => ({ value: title, title }));

/** 0121 Form: the footer rule scans while saving; the status line drops in, a failure shakes it. */
export function Demo() {
  const state = signal<"idle" | "busy" | "saved" | "failed">("idle");
  const message = () => ({ idle: "", busy: copy.form.busy, saved: copy.form.saved, failed: copy.form.failed })[state()];
  const next = () => state.set(({ idle: "busy", busy: "saved", saved: "failed", failed: "busy" } as const)[state()]);
  const fields = () => (
    <View class="gap-4">
      <TextField label={copy.form.name_label} />
      <Select label={copy.form.rate_label} items={RATES} value={RATES[0].value} />
    </View>
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <Form title={copy.form.title} submit={copy.form.submit} reset={copy.form.reset} message={message()} loading={state() === "busy"} invalid={state() === "failed"} onSubmit={next} onReset={() => state.set("idle")}>
            {fields()}
          </Form>
          <Form title={copy.form.title} submit={copy.form.submit} message={copy.form.saved} variant="bare">
            {fields()}
          </Form>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <Form title={copy.form.title} submit={copy.form.submit} reset={copy.form.reset} message={copy.form.busy} loading>
          {fields()}
        </Form>
      </Section>
    </View>
  );
}
