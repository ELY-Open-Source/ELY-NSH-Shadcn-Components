import { Picker, signal, Text, View } from "nsh";
import { AttachmentBar } from "ely/shadcn";
import { copy } from "../copy/files";
import { fill } from "../copy/shared";
import { Section } from "../section";

const a = copy.attachmentbar;
const LABELS = [a.add_a11y, a.remove_a11y, a.count, a.more, copy.units];

/** 0254 AttachmentBar: chips that wrap, the ones past the most behind one more, or a line that scrolls sideways. */
export function Demo() {
  const files = signal([
    { name: "build.log", size: 88_300 },
    { name: "deploy.toml", size: 2_140 },
    { name: "checkout-error-on-mobile-safari-after-redirect.png", size: 1_420_000 },
    { name: "network-trace.json", size: 312_000 },
  ]);
  const done = signal("");
  const add = async () => {
    const picked = await Picker.pickFiles({ multiple: true });
    files.set([...files(), ...picked.map(({ name, size }) => ({ name, size }))]);
  };
  const bar = (variant: "chips" | "rail") => (
    <AttachmentBar
      label={a.label}
      files={files().map((file) => file.name)}
      sizes={files().map((file) => file.size)}
      max={variant === "chips" ? 3 : 0}
      labels={LABELS}
      variant={variant}
      onAdd={add}
      onOpen={({ index }) => done.set(fill(copy.filelist.open_a11y, { name: files()[index].name }))}
      onRemove={({ index }) => files.set(files().filter((_, i) => i !== index))}
    />
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-8">
          {bar("chips")}
          {bar("rail")}
        </View>
      </Section>
      {done() ? <Text class="text-sm text-muted-foreground">{done()}</Text> : null}
    </View>
  );
}
