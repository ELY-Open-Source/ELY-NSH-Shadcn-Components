import { View } from "nsh";
import { VideoGrid } from "ely/shadcn";
import scope from "../assets/scope.mp4";
import { copy } from "../copy/communication";
import { Section } from "../section";

const c = copy.call;
const LABELS = [c.muted_a11y, c.speaking_a11y, c.pin, c.unpin, c.more];
const NAMES = c.names.split(" | ");
const SOURCES = [scope, "", "", scope, "", ""];

/** 0281 VideoGrid: the speaker's frame breathes vermilion; a pinned tile carries a pin tab; the count tile stands for the rest. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <VideoGrid label={c.label} names={NAMES} sources={SOURCES} muted={[2, 4]} speaker={0} labels={LABELS} max={4} />
          <VideoGrid label={c.label} names={NAMES} sources={SOURCES} muted={[2]} speaker={3} labels={LABELS} max={4} variant="spotlight" />
        </View>
      </Section>
    </View>
  );
}
