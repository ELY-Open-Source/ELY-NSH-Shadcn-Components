import { signal, View } from "nsh";
import { HamburgerMenu } from "ely/shadcn";
import { copy } from "../copy/navigation";
import { Section } from "../section";

const ITEMS = copy.hamburger.items.split(" | ");

/** 0180 HamburgerMenu: the three bars fold into a cross as the drawer slides in. */
export function Demo() {
  const at = signal(0);
  const menu = (variant?: "panel") => (
    <HamburgerMenu open={copy.hamburger.open_a11y} close={copy.hamburger.close_a11y} items={ITEMS} current={at()} footer={copy.hamburger.footer} variant={variant} onNavigate={({ index }) => at.set(index)} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6 w-80">
          {menu()}
          {menu("panel")}
        </View>
      </Section>
    </View>
  );
}
