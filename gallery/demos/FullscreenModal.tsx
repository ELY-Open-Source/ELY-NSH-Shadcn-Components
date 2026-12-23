import { signal, View } from "nsh";
import { Button, CodeBlock, FullscreenModal, Select, TextField } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/overlays";
import { Section } from "../section";

const PRESETS = ["Next.js", "Astro", "SvelteKit", "Vite"].map((title) => ({ value: title, title }));

const LOG = `09:41:02  Cloning github.com/acme/acme-web (branch: main, commit: 9f2c1e4)
09:41:03  Restored build cache from the previous deployment
09:41:04  Running "pnpm install --frozen-lockfile"
09:41:09  Packages: 612 reused, 0 downloaded
09:41:10  Running "pnpm build"
09:41:24  Compiled successfully in 13.8s
09:41:26  Collected 48 static pages
09:41:29  Uploaded 214 files to the edge network
09:41:31  Deployment ready at https://acme-web-9f2c1e.example.app`;

/** 0189 FullscreenModal: a form in a column, and a build log across the screen. */
export function Demo() {
  const open = signal<"project" | "logs" | null>(null);
  const close = () => open.set(null);
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <HStack>
          <Button label={copy.fullscreen.open} variant="outline" onPress={() => open.set("project")} />
          <Button label={copy.fullscreen.logs_open} variant="outline" onPress={() => open.set("logs")} />
        </HStack>
      </Section>
      <FullscreenModal open={open() === "project"} title={copy.fullscreen.title} close={copy.fullscreen.close_a11y} action={copy.fullscreen.action} onAction={close} onClose={close}>
        <TextField label={copy.fullscreen.name} value="acme-web" />
        <Select label={copy.fullscreen.preset} items={PRESETS} value={PRESETS[0].value} />
        <TextField label={copy.fullscreen.command} value="pnpm build" hint={copy.fullscreen.command_hint} />
      </FullscreenModal>
      <FullscreenModal open={open() === "logs"} title={copy.fullscreen.logs_title} close={copy.fullscreen.close_a11y} action={copy.fullscreen.logs_action} variant="wide" onAction={close} onClose={close}>
        <CodeBlock code={LOG} title="build.log" variant="bare" />
      </FullscreenModal>
    </View>
  );
}
