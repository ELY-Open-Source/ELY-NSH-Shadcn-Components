import { signal, View } from "nsh";
import { ActionSheet, Button } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/overlays";
import { Section } from "../section";

const DEPLOYMENT = "acme-web-9f2c1e";
const DOMAIN = "acme.com";

/** 0185 ActionSheet: what can be done with a deployment and with a domain. */
export function Demo() {
  const open = signal<"deployment" | "domain" | null>(null);
  const close = () => open.set(null);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <HStack>
          <Button label={copy.actionsheet.open} variant="outline" onPress={() => open.set("deployment")} />
          <Button label={copy.actionsheet.domain_open} variant="outline" onPress={() => open.set("domain")} />
        </HStack>
      </Section>
      <ActionSheet
        open={open() === "deployment"}
        title={DEPLOYMENT}
        message={copy.actionsheet.message}
        actions={copy.actionsheet.actions.split(" | ")}
        danger={copy.actionsheet.danger}
        cancel={copy.actionsheet.cancel}
        onSelect={close}
        onCancel={close}
      />
      <ActionSheet
        open={open() === "domain"}
        title={DOMAIN}
        message={copy.actionsheet.domain_message}
        actions={copy.actionsheet.domain_actions.split(" | ")}
        danger={copy.actionsheet.domain_danger}
        cancel={copy.actionsheet.cancel}
        variant="joined"
        onSelect={close}
        onCancel={close}
      />
    </View>
  );
}
