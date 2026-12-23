import { View } from "nsh";
import { Button } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/buttons";
import { Section } from "../section";

/** 0001 Button, with 0006 LinkButton as its link variant: its looks, icons, sizes and disabled state. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <HStack>
          <Button label={copy.button.deploy} />
          <Button label={copy.button.delete} variant="destructive" />
          <Button label={copy.button.logs} variant="outline" />
          <Button label={copy.button.invite} variant="secondary" />
          <Button label={copy.button.cancel} variant="ghost" />
          <Button label={copy.button.docs} variant="link" />
        </HStack>
      </Section>
      <Section title={copy.button.icons}>
        <HStack>
          <Button label={copy.button.newProject} icon="plus" />
          <Button label={copy.button.addDomain} icon="globe" variant="outline" />
          <Button label={copy.button.redeploy} icon="turn" variant="secondary" />
          <Button label={copy.button.remove} icon="trash" variant="ghost" />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <Button label={copy.button.small} size="small" />
          <Button label={copy.button.default} />
          <Button label={copy.button.large} size="large" />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <HStack>
          <Button label={copy.button.deploy} disabled />
          <Button label={copy.button.delete} variant="destructive" disabled />
          <Button label={copy.button.logs} variant="outline" disabled />
          <Button label={copy.button.invite} variant="secondary" disabled />
        </HStack>
      </Section>
    </View>
  );
}
