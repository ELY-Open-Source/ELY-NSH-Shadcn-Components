import { cleanup, Picker, signal, Text, View } from "nsh";
import { ImageUploader } from "ely/shadcn";
import panel from "../assets/site-launch.webp?url";
import take from "../assets/episode.webp?url";
import { copy } from "../copy/files";
import { fill } from "../copy/shared";
import { Section } from "../section";

const u = copy.imageuploader;
const LABELS = [u.choose, u.replace, u.remove_a11y, u.hint, u.alt, u.uploading];
const TYPES = ["image/png", "image/jpeg"];
const LIMIT = 10 * 1024 * 1024;

/** One frame with its own picture and upload; a file it cannot take says why. */
function Uploader(props: { label: string; start?: string; variant?: "wide" }) {
  const src = signal(props.start ?? "");
  const progress = signal<number | null>(null);
  const refusal = signal("");
  const timer = setInterval(() => {
    const share = progress();
    if (share !== null) progress.set(share < 1 ? Math.min(1, share + 0.1) : null);
  }, 150);
  const show = (picture: string) => {
    if (src().startsWith("blob:")) URL.revokeObjectURL(src());
    src.set(picture);
  };
  let gone = false;
  cleanup(() => {
    gone = true;
    clearInterval(timer);
    show("");
  });
  const upload = (picture: string) => {
    refusal.set("");
    show(picture);
    progress.set(0);
  };
  const choose = async () => {
    const [picked] = await Picker.pickImages();
    if (gone || !picked) return;
    const { name, size, type } = picked.file;
    if (!TYPES.includes(type)) refusal.set(fill(u.wrong_type, { name }));
    else if (size > LIMIT) refusal.set(fill(copy.fileupload.too_large, { name, limit: "10 MB" }));
    else upload(URL.createObjectURL(picked.file));
  };
  // The web hands over a dropped file's name alone, which shows no picture.
  const drop = ([file]: string[]) => file.startsWith("file://") && /\.(png|jpe?g)$/i.test(file) && upload(file);
  return (
    <View class="gap-2">
      <ImageUploader
        label={props.label}
        src={src()}
        progress={progress()}
        labels={LABELS}
        variant={props.variant}
        onChoose={choose}
        onDrop={({ files }) => drop(files)}
        onRemove={() => show("")}
      />
      {refusal() ? <Text class="text-sm text-destructive">{refusal()}</Text> : null}
    </View>
  );
}

/** 0253 ImageUploader: choose a picture and it shows while it uploads; then a button replaces it and another removes it. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap items-start gap-6">
          <View class="w-44">
            <Uploader label={u.label} start={take} />
          </View>
          <View class="w-full max-w-xs">
            <Uploader label={u.banner_label} variant="wide" />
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
