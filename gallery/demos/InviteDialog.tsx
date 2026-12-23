import { signal, Text, View } from "nsh";
import { Button, InviteDialog } from "ely/shadcn";
import { copy } from "../copy/communication";
import { Section } from "../section";

const i = copy.invite;
const LABELS = [i.email_label, i.email_placeholder, ...i.roles.split(" | "), i.role_label, i.send, i.cancel, i.invalid, i.duplicate, i.remove_a11y];

/** 0278 InviteDialog: type addresses with Return or a comma after each, choose a role, send. */
export function Demo() {
  const open = signal(false);
  const sent = signal("");
  const send = ({ emails }: { emails: string }) => {
    sent.set(emails.replaceAll(",", ", "));
    open.set(false);
  };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-md">
          <InviteDialog title={i.title} body={i.body} labels={[...LABELS.slice(0, 7), "", ...LABELS.slice(8)]} variant="inline" onSend={send} />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="flex-row items-center gap-4">
          <Button label={i.title} variant="outline" onPress={() => open.set(true)} />
          <Text class="text-sm text-muted-foreground">{sent()}</Text>
        </View>
      </Section>
      <InviteDialog title={i.title} body={i.body} open={open()} labels={LABELS} onSend={send} onCancel={() => open.set(false)} />
    </View>
  );
}
