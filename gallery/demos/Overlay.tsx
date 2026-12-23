import { signal, Text, View } from "nsh";
import { Button, Overlay } from "ely/shadcn";
import { copy } from "../copy/overlays";
import { Section } from "../section";

const ROWS = copy.drawer.rows.split(" | ").slice(1);
const VALUES = copy.drawer.values.split(" | ").slice(1);
const SECRETS = ["DATABASE_URL", "SESSION_SECRET", "STRIPE_KEY", "MAIL_TOKEN"];

/** 0198 Overlay: a card covered while it deploys, and secrets nobody should read while they change. */
export function Demo() {
  const deploying = signal(true);
  const rotating = signal(true);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-xl">
          <Overlay open={deploying()} message={copy.overlay.message} detail={copy.overlay.detail} dismiss={copy.overlay.dismiss} onDismiss={() => deploying.set(false)}>
            <View class="gap-6 rounded-xl border border-border p-6">
              <View class="flex-row items-center justify-between">
                <Text class="font-semibold text-foreground">acme-web</Text>
                <Button label={copy.overlay.open} variant="outline" size="small" onPress={() => deploying.set(true)} />
              </View>
              <View class="gap-3">
                {ROWS.map((row, i) => (
                  <View class="flex-row justify-between">
                    <Text class="text-sm text-muted-foreground">{row}</Text>
                    <Text class="text-sm text-foreground">{VALUES[i]}</Text>
                  </View>
                ))}
              </View>
            </View>
          </Overlay>
        </View>
      </Section>
      <Section title={copy.overlay.secrets_open}>
        <View class="w-full max-w-xl">
          <Overlay open={rotating()} message={copy.overlay.secrets_message} detail={copy.overlay.secrets_detail} variant="blur">
            <View class="gap-4 rounded-xl border border-border p-6">
              {SECRETS.map((name) => (
                <View class="flex-row justify-between gap-4">
                  <Text class="font-mono text-[13px] text-foreground">{name}</Text>
                  <Text class="font-mono text-[13px] text-muted-foreground">••••••••••••</Text>
                </View>
              ))}
            </View>
          </Overlay>
        </View>
        <Button class="self-start" label={rotating() ? copy.overlay.dismiss : copy.overlay.secrets_open} variant="outline" size="small" onPress={() => rotating.set(!rotating())} />
      </Section>
    </View>
  );
}
