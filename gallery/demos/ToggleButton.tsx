import { signal, Text, View } from "nsh";
import { ToggleButton } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy, fill } from "../copy/buttons";
import { Section } from "../section";

/** A toggle with its state written below. */
function Labeled(props: { label: string; variant?: "default" | "outline"; size?: "small" | "default" | "large"; disabled?: boolean }) {
  const on = signal(false);
  return (
    <View class="items-start gap-2">
      <ToggleButton
        label={props.label}
        pressed={on()}
        variant={props.variant}
        size={props.size}
        disabled={props.disabled}
        onChange={({ value }) => on.set(value)}
      />
      <Text class="font-mono text-xs text-foreground">
        {fill(copy.toggle.state, { label: props.label, state: on() ? copy.toggle.on : copy.toggle.off })}
      </Text>
    </View>
  );
}

/** 0003 ToggleButton: press to latch on, press again to release. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <HStack>
          <Labeled label={copy.toggle.mute} />
          <Labeled label={copy.toggle.solo} variant="outline" />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <Labeled label={copy.toggle.arm} size="small" />
          <Labeled label={copy.toggle.arm} />
          <Labeled label={copy.toggle.arm} size="large" />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <Labeled label={copy.toggle.arm} disabled />
      </Section>
    </View>
  );
}
