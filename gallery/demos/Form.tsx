import { signal, View } from "nsh";
import { Form, Select, TextField } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const REGIONS = copy.form.region_options.split(" | ").map((title) => ({ value: title, title }));

/** 0121 Form: save to see it busy, then done. */
export function Demo() {
  const state = signal<"idle" | "busy" | "saved">("idle");
  const message = () => ({ idle: copy.form.idle, busy: copy.form.busy, saved: copy.form.saved })[state()];
  const save = () => {
    state.set("busy");
    setTimeout(() => state.set("saved"), 1200);
  };
  const fields = () => (
    <View class="gap-6">
      <TextField label={copy.form.name_label} value="acme-web" />
      <Select label={copy.form.region_label} items={REGIONS} value={REGIONS[0].value} />
    </View>
  );
  return (
    <View class="w-full max-w-xl gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-10">
          <View accessibilityState={{ busy: state() === "busy" }}>
            <Form title={copy.form.title} submit={copy.form.submit} reset={copy.form.reset} message={message()} loading={state() === "busy"} onSubmit={save} onReset={() => state.set("idle")}>
              {fields()}
            </Form>
          </View>
          <Form title={copy.form.title} submit={copy.form.submit} reset={copy.form.reset} message={copy.form.idle} variant="plain">
            {fields()}
          </Form>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="gap-6">
          <Form title={copy.form.title} submit={copy.form.submit} reset={copy.form.reset} message={copy.form.busy} loading>
            <TextField label={copy.form.name_label} value="acme-web" disabled />
          </Form>
          <Form title={copy.form.title} submit={copy.form.submit} reset={copy.form.reset} message={copy.form.failed} invalid>
            <TextField label={copy.form.name_label} value="acme-web" invalid />
          </Form>
        </View>
      </Section>
    </View>
  );
}
