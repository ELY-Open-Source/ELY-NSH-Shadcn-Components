import { signal, Text, View } from "nsh";
import { FilePreview, type FilePreviewProps } from "ely/shadcn";
import panel from "../assets/site-launch.webp?url";
import scope from "../assets/film.mp4";
import { copy } from "../copy/files";
import { fill } from "../copy/shared";
import { Section } from "../section";

const p = copy.filepreview;
const LABELS = [p.kinds, p.unsupported_title, p.unsupported_body, p.download];
const CONFIG = `[build]
command = "pnpm build"
output = "dist"
node = "24"

[functions]
region = "fra1"
memory_mb = 1024`;

/** 0251 FilePreview: text beside its line numbers, a picture, a clip, and a file that has no preview. */
export function Demo() {
  const done = signal("");
  const preview = (name: string, look: Partial<FilePreviewProps>) => (
    <FilePreview label={p.label} name={name} labels={LABELS} {...look} onDownload={() => done.set(fill(copy.filecard.download_a11y, { name }))} />
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-xl gap-8">
          {preview("deploy.toml", { text: CONFIG })}
          {preview("product-tour.mp4", { src: scope })}
          {preview("fonts.zip", {})}
          {preview("hero-image.png", { src: panel, variant: "plain" })}
        </View>
      </Section>
      {done() ? <Text class="text-sm text-muted-foreground">{done()}</Text> : null}
    </View>
  );
}
