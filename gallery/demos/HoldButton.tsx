import { signal, Text, View } from "nsh";
import { HoldButton } from "ely/shadcn";
import { copy, fill } from "../copy/buttons";
import { Section } from "../section";

/** 0009 HoldButton: keep pressing until the bar fills; let go early and it runs back. */
export function Demo() {
  const confirmed = signal(0);
  const confirm = () => confirmed.set(confirmed() + 1);
  return (
    <View class="gap-6 items-start">
      <Section title={copy.sections.variants}>
        <View class="gap-3 items-start">
          <HoldButton label={copy.hold.confirm} onConfirm={confirm} />
          <HoldButton label={copy.hold.erase} variant="erase" onConfirm={confirm} />
          <HoldButton label={copy.hold.estop} variant="emergency" onConfirm={confirm} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-3 items-start">
          <HoldButton label={copy.hold.confirm} size="small" onConfirm={confirm} />
          <HoldButton label={copy.hold.confirm} size="large" onConfirm={confirm} />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="gap-2 items-start">
          <HoldButton label={copy.hold.confirm} disabled />
          <Text class="font-mono text-xs text-foreground">{fill(copy.hold.confirmed, { n: confirmed() })}</Text>
        </View>
      </Section>
    </View>
  );
}
