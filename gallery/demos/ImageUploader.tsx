import { Picker, View, signal } from "nsh";
import { ImageUploader } from "ely/shadcn";
import panel from "../assets/panel.png?url";
import { copy } from "../copy/files";
import { Section } from "../section";

const i = copy.imageuploader;
const LABELS = [i.choose, i.replace, i.remove_a11y, i.hint, i.alt, i.uploading];

/** 0253 ImageUploader: pick a photo and the veil lifts off it as it uploads; the finish flashes the frame. */
export function Demo() {
  const src = signal(panel);
  const progress = signal<number | null>(null);
  const run = () => {
    progress.set(0);
    const step = () => {
      const next = Math.min(1, (progress() ?? 0) + 0.1);
      progress.set(next);
      if (next < 1) setTimeout(step, 120);
    };
    setTimeout(step, 120);
  };
  const choose = async () => {
    const [picked] = await Picker.pickImages();
    if (!picked) return;
    src.set(URL.createObjectURL(picked.file));
    run();
  };
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-4">
          <View class="flex-1"><ImageUploader label={i.label} src={src()} progress={progress()} labels={LABELS} onChoose={choose} onRemove={() => src.set("")} /></View>
          <View class="flex-1"><ImageUploader label={i.label} labels={LABELS} variant="wide" onChoose={choose} /></View>
        </View>
      </Section>
    </View>
  );
}
