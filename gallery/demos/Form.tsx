import { signal, View } from "nsh";
import { Form, Select, TextField } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const REGIONS = copy.form.region_options.split(" | ").map((title) => ({ value: title, title }));
const NAME = "acme-web";
const MESSAGES = { idle: copy.form.idle, busy: copy.form.busy, saved: copy.form.saved, failed: copy.form.failed };

/** Settings to save, with the outcome `ends` once they are sent. */
function Settings(props: { starts?: keyof typeof MESSAGES; ends?: "saved" | "failed"; variant?: "plain" }) {
  const state = signal(props.starts ?? "idle");
  const name = signal(NAME);
  const region = signal(REGIONS[0].value);
  let sending: ReturnType<typeof setTimeout> | undefined;
  const save = () => {
    state.set("busy");
    sending = setTimeout(() => state.set(props.ends ?? "saved"), 1200);
  };
  const reset = () => {
    clearTimeout(sending);
    state.set("idle");
    name.set(NAME);
    region.set(REGIONS[0].value);
  };
  return (
    <View accessibilityState={{ busy: state() === "busy" }}>
      <Form title={copy.form.title} submit={copy.form.submit} reset={copy.form.reset} message={MESSAGES[state()]} loading={state() === "busy"} invalid={state() === "failed"} variant={props.variant} onSubmit={save} onReset={reset}>
        <TextField label={copy.form.name_label} value={name()} disabled={state() === "busy"} invalid={state() === "failed"} onChange={({ value }) => name.set(value)} />
        <Select label={copy.form.region_label} items={REGIONS} value={region()} disabled={state() === "busy"} onChange={({ value }) => region.set(value)} />
      </Form>
    </View>
  );
}

/** 0121 Form: save to see it busy, then done or refused; reset takes everything back. */
export function Demo() {
  return (
    <View class="w-full max-w-xl gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-10">
          <Settings />
          <Settings variant="plain" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="gap-6">
          <Settings starts="busy" />
          <Settings starts="failed" ends="failed" />
        </View>
      </Section>
    </View>
  );
}
