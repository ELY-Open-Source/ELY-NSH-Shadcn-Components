import { signal, Text, View } from "nsh";
import { NavItem, NumberField, Popover, SearchField } from "ely/shadcn";
import { copy } from "../copy/overlays";
import { Section } from "../section";

const TEAMS = ["Acme", "Northwind", "Mia Chen"];

/** 0186 Popover: two settings to change in passing, and a list of teams that closes on a choice. */
export function Demo() {
  const open = signal(false);
  const team = signal(TEAMS[0]);
  const query = signal("");
  const choose = (name: string) => {
    team.set(name);
    open.set(false);
  };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-2">
          <Popover trigger={copy.popover.trigger} title={copy.popover.title} close={copy.popover.close_a11y}>
            <Text class="text-sm text-muted-foreground">{copy.popover.body}</Text>
            <NumberField label={copy.popover.memory} value={1024} range={{ min: 128, max: 3072, step: 128 }} size="small" />
            <NumberField label={copy.popover.timeout} value={30} range={{ min: 1, max: 300, step: 1 }} size="small" />
          </Popover>
          <Popover trigger={copy.popover.team_trigger} title={copy.popover.team_trigger} open={open()} variant="flush" onToggle={(e) => open.set(e.open)}>
            <SearchField label={copy.popover.team_search} placeholder={copy.popover.team_search} clear={copy.popover.team_clear} variant="ghost" onChange={({ value }) => query.set(value)} />
            <View class="p-1">
              {TEAMS.filter((name) => name.toLowerCase().includes(query().toLowerCase())).map((name) => (
                <NavItem label={name} glyph={name === team() ? "check" : "users"} current={name === team()} onPress={() => choose(name)} />
              ))}
            </View>
          </Popover>
        </View>
      </Section>
    </View>
  );
}
