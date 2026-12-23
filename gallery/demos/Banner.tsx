import { signal, View } from "nsh";
import { Banner, Button } from "ely/shadcn";
import { copy } from "../copy/overlays";
import { Section } from "../section";

const BANNERS = [
  { variant: "default", message: copy.banner.message, action: copy.banner.action },
  { variant: "warning", message: copy.banner.warning, action: copy.banner.warning_action },
] as const;

/** 0192 Banner: an announcement and a warning; the app takes away the ones that are dismissed. */
export function Demo() {
  const closed = signal<string[]>([]);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="items-start gap-4">
          {BANNERS.filter((banner) => !closed().includes(banner.variant)).map((banner) => (
            <Banner {...banner} dismiss={copy.banner.dismiss_a11y} onDismiss={() => closed.set([...closed(), banner.variant])} />
          ))}
          {closed().length ? <Button label={copy.banner.restore} variant="outline" size="small" onPress={() => closed.set([])} /> : null}
        </View>
      </Section>
    </View>
  );
}
