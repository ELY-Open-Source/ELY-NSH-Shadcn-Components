import { signal, Text, View } from "nsh";
import { HamburgerMenu } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const ITEMS = copy.hamburger.items.split(" | ");

/** 0180 HamburgerMenu: in the header of a phone's screen; a drawer over the page, or a panel in it. */
export function Demo() {
  const at = signal(0);
  const menu = (variant?: "panel") => (
    <HamburgerMenu open={copy.hamburger.open_a11y} close={copy.hamburger.close_a11y} items={ITEMS} current={at()} footer={copy.hamburger.footer} variant={variant} onNavigate={({ index }) => at.set(index)} />
  );
  const page = () => (
    <View class="gap-4 p-6">
      <Text class="text-xl font-semibold tracking-tight text-foreground">{ITEMS[at()]}</Text>
      <View class="h-32 rounded-lg bg-muted" />
    </View>
  );
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <View class="w-full max-w-sm overflow-hidden rounded-xl border border-border">
          <View class="flex-row items-center gap-2 border-b border-border px-3 py-2">
            {menu()}
            <Text class="text-base font-semibold tracking-tight text-foreground">Acme</Text>
          </View>
          {page()}
        </View>
      </Section>
      <Section title={copy.looks.panel}>
        <View class="w-full max-w-sm overflow-hidden rounded-xl border border-border">
          <View class="border-b border-border px-3 py-2">{menu("panel")}</View>
          {page()}
        </View>
      </Section>
    </View>
  );
}
