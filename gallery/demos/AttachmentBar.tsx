import { Picker, View, signal } from "nsh";
import { AttachmentBar } from "ely/shadcn";
import { copy } from "../copy/files";
import { Section } from "../section";

const a = copy.attachmentbar;
const LABELS = [a.add_a11y, a.remove_a11y, a.count, a.more, copy.fileupload.units];

/** 0254 AttachmentBar: chips snap in; a removed chip squeezes shut; past the limit the rest fold into +N. */
export function Demo() {
  const files = signal(a.files.split(" | "));
  const sizes = signal([88_300, 2_140, 1_420_000, 6_800_000]);
  const add = async () => {
    const picked = await Picker.pickFiles({ multiple: true });
    files.set([...files(), ...picked.map((f) => f.name)]);
    sizes.set([...sizes(), ...picked.map((f) => f.size)]);
  };
  const remove = (i: number) => {
    files.set(files().filter((_, k) => k !== i));
    sizes.set(sizes().filter((_, k) => k !== i));
  };
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <AttachmentBar label={a.label} files={files()} sizes={sizes()} max={2} labels={LABELS} onAdd={add} onRemove={({ index }) => remove(index)} />
          <AttachmentBar label={a.label} files={files()} sizes={sizes()} labels={LABELS} variant="rail" onAdd={add} onRemove={({ index }) => remove(index)} />
        </View>
      </Section>
    </View>
  );
}
