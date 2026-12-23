import { View, signal } from "nsh";
import { Button, InviteDialog } from "ely/shadcn";
import { copy } from "../copy/communication";
import { Section } from "../section";

const i = copy.invite;
const LABELS = [i.email_label, i.email_placeholder, ...i.roles.split(" | "), i.role_label, i.send, i.cancel, i.invalid, i.duplicate, i.remove_a11y];

/** 0278 InviteDialog: return or a comma turns an address into a chip; a bad or repeated one shakes the field red. */
export function Demo() {
  const open = signal(false);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4 items-start">
          <Button label={i.title} variant="primary" onPress={() => open.set(true)} />
          <InviteDialog title={i.title} body={i.body} labels={LABELS} variant="inline" />
        </View>
      </Section>
      <InviteDialog title={i.title} body={i.body} open={open()} labels={LABELS} onSend={() => open.set(false)} onCancel={() => open.set(false)} />
    </View>
  );
}
