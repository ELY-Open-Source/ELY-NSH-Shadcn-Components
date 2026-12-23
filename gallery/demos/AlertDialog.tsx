import { signal, View } from "nsh";
import { AlertDialog, Button } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy, fill } from "../copy/overlays";
import { Section } from "../section";

const DEPLOYMENT = "acme-web-9f2c1e";
const DOMAIN = "acme.com";

/** 0182 AlertDialog: a step that can be taken back, and one that cannot. */
export function Demo() {
  const asking = signal<"promote" | "remove" | null>(null);
  const answer = () => asking.set(null);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <HStack>
          <Button label={copy.alertdialog.open} variant="outline" onPress={() => asking.set("promote")} />
          <Button label={copy.alertdialog.danger_open} variant="destructive" onPress={() => asking.set("remove")} />
        </HStack>
      </Section>
      <AlertDialog
        open={asking() === "promote"}
        title={copy.alertdialog.title}
        body={fill(copy.alertdialog.body, { name: DEPLOYMENT })}
        confirm={copy.alertdialog.confirm}
        cancel={copy.alertdialog.cancel}
        onConfirm={answer}
        onCancel={answer}
      />
      <AlertDialog
        open={asking() === "remove"}
        title={fill(copy.alertdialog.danger_title, { domain: DOMAIN })}
        body={copy.alertdialog.danger_body}
        confirm={copy.alertdialog.danger_confirm}
        cancel={copy.alertdialog.cancel}
        variant="destructive"
        onConfirm={answer}
        onCancel={answer}
      />
    </View>
  );
}
