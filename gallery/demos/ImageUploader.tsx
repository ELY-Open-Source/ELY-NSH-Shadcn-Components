import { cleanup, Picker, signal, Text, View } from "nsh";
import { ImageUploader } from "ely/shadcn";
import panel from "../assets/panel.png?url";
import take from "../assets/take2.png?url";
import { copy } from "../copy/files";
import { fill } from "../copy/shared";
import { Section } from "../section";

const u = copy.imageuploader;
const LABELS = [u.choose, u.replace, u.remove_a11y, u.hint, u.alt, u.uploading];
const TYPES = ["image/png", "image/jpeg"];
const LIMIT = 10 * 1024 * 1024;

/** One frame with its own picture and upload; a picture over the limit says so. */
function Uploader(props: { label: string; start?: string; variant?: "wide" }) {
  const src = signal(props.start ?? "");
  const progress = signal<number | null>(null);
  const large = signal("");
  const timer = setInterval(() => {
    const share = progress();
    if (share !== null) progress.set(share < 1 ? Math.min(1, share + 0.1) : null);
  }, 150);
  cleanup(() => clearInterval(timer));
  const upload = (picture: string) => {
    large.set("");
    src.set(picture);
    progress.set(0);
  };
  const choose = async () => {
    const [picked] = await Picker.pickImages();
    if (!picked || !TYPES.includes(picked.file.type)) return;
    if (picked.file.size > LIMIT) large.set(picked.file.name);
    else upload(URL.createObjectURL(picked.file));
  };
  // The web hands over a dropped file's name alone, which shows no picture.
  const drop = ([file]: string[]) => file.startsWith("file:") && /\.(png|jpe?g)$/i.test(file) && upload(file);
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
        onRemove={() => src.set("")}
      />
      {large() ? <Text class="text-sm text-destructive">{fill(copy.fileupload.too_large, { name: large(), limit: "10 MB" })}</Text> : null}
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
