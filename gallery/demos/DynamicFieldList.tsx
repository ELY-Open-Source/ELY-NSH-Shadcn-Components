import { View } from "nsh";
import { DynamicFieldList } from "ely/shadcn";
import { copy } from "../copy/forms";
import { Section } from "../section";

const SERVERS = ["ns1.acme-dns.com", "ns2.acme-dns.com", "ns3.acme-dns.com", "ns4.acme-dns.com"];
const ACTIONS = [copy.fieldlist.remove_a11y, copy.fieldlist.up_a11y, copy.fieldlist.down_a11y];

/** 0137 DynamicFieldList: fields to add, move and remove, up to four. */
export function Demo() {
  const list = (items: string[], variant?: "table") => (
    <DynamicFieldList title={copy.fieldlist.title} itemLabel={copy.fieldlist.item_label} items={items} max={4} add={copy.fieldlist.add} limit={copy.fieldlist.limit} actions={ACTIONS} variant={variant} />
  );
  return (
    <View class="w-full max-w-xl gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-10">
          {list(SERVERS.slice(0, 3))}
          {list(SERVERS.slice(0, 3), "table")}
        </View>
      </Section>
      <Section title={copy.sections.states}>{list(SERVERS)}</Section>
    </View>
  );
}
