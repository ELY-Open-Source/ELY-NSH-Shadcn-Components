import { Picker, signal, View } from "nsh";
import { ImageUploader } from "ely/shadcn";
import panel from "../assets/site-launch.webp?url";
import take from "../assets/episode.webp?url";
import { copy } from "../copy/files";
import { Section } from "../section";

const u = copy.imageuploader;
const LABELS = [u.choose, u.replace, u.remove_a11y, u.hint, u.alt, u.uploading];

/** 0253 ImageUploader: choose a picture and it shows while it uploads; then a button replaces it and another removes it. */
export function Demo() {
  const src = signal(take);
  const progress = signal<number | null>(null);
  const upload = () => {
    const share = Math.min(1, (progress() ?? 0) + 0.1);
    progress.set(share);
    if (share < 1) setTimeout(upload, 150);
  };
  const choose = async () => {
    const [picked] = await Picker.pickImages();
    if (!picked) return;
    src.set(URL.createObjectURL(picked.file));
    progress.set(0);
    upload();
  };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap items-start gap-6">
          <View class="w-44">
            <ImageUploader label={u.label} src={src()} progress={progress()} labels={LABELS} onChoose={choose} onRemove={() => src.set("")} />
          </View>
          <View class="w-full max-w-xs">
            <ImageUploader label={u.banner_label} labels={LABELS} variant="wide" onChoose={choose} />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-full max-w-xs">
          <ImageUploader label={u.banner_label} src={panel} progress={0.4} labels={LABELS} variant="wide" />
        </View>
      </Section>
    </View>
  );
}
