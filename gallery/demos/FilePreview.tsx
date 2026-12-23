import { View } from "nsh";
import { FilePreview } from "ely/shadcn";
import panel from "../assets/site-launch.webp?url";
import scope from "../assets/film.mp4";
import { copy } from "../copy/files";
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
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-xl gap-8">
          <FilePreview label={p.label} name="deploy.toml" text={CONFIG} labels={LABELS} />
          <FilePreview label={p.label} name="product-tour.mp4" src={scope} labels={LABELS} />
          <FilePreview label={p.label} name="fonts.zip" labels={LABELS} />
          <FilePreview label={p.label} name="hero-image.png" src={panel} labels={LABELS} variant="plain" />
        </View>
      </Section>
    </View>
  );
}
