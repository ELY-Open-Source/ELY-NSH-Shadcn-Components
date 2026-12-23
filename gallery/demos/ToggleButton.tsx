import { signal, View } from "nsh";
import { ToggleButton, type ToggleButtonProps } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/buttons";
import { Section } from "../section";

/** A toggle that keeps its own state, from `pressed`. */
function Toggle(props: ToggleButtonProps) {
  const on = signal(props.pressed ?? false);
  return <ToggleButton {...props} pressed={on()} onChange={({ value }) => on.set(value)} />;
}

/** 0003 ToggleButton: a press turns it on, another turns it off. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <HStack>
          <Toggle label={copy.toggle.star} icon="star" pressed />
          <Toggle label={copy.toggle.watch} icon="eye" />
          <Toggle label={copy.toggle.pin} icon="pin" />
        </HStack>
        <HStack>
          <Toggle label={copy.toggle.star} icon="star" variant="outline" pressed />
          <Toggle label={copy.toggle.watch} icon="eye" variant="outline" />
          <Toggle label={copy.toggle.pin} icon="pin" variant="outline" />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <Toggle label={copy.toggle.live} variant="outline" size="small" />
          <Toggle label={copy.toggle.live} variant="outline" />
          <Toggle label={copy.toggle.live} variant="outline" size="large" />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <HStack>
          <Toggle label={copy.toggle.live} variant="outline" disabled />
          <Toggle label={copy.toggle.live} variant="outline" pressed disabled />
        </HStack>
      </Section>
    </View>
  );
}
