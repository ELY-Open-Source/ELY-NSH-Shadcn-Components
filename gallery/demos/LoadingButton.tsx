import { signal, split, View } from "nsh";
import { LoadingButton, type LoadingButtonProps } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/buttons";
import { Section } from "../section";

const WORK_MS = 2500;

/** A button whose work runs for a moment after each press. */
function Worker(props: LoadingButtonProps & { busy: string }) {
  const [own, look] = split(props, ["label", "busy"]);
  const working = signal(false);
  const work = () => {
    working.set(true);
    setTimeout(() => working.set(false), WORK_MS);
  };
  return <LoadingButton {...look} label={working() ? own.busy : own.label} loading={working()} onPress={work} />;
}

/** 0010 LoadingButton: while its work runs it takes no presses and a spinner stands where its icon was. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <HStack>
          <Worker label={copy.loading.deploy} busy={copy.loading.deploying} icon="upload" />
          <Worker label={copy.loading.save} busy={copy.loading.saving} variant="outline" />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <LoadingButton label={copy.loading.deploying} loading size="small" />
          <LoadingButton label={copy.loading.deploying} loading />
          <LoadingButton label={copy.loading.deploying} loading size="large" />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <HStack>
          <LoadingButton label={copy.loading.deploying} loading />
          <LoadingButton label={copy.loading.saving} loading variant="outline" />
        </HStack>
      </Section>
    </View>
  );
}
