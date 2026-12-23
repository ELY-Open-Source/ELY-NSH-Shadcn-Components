import { Picker, View, signal } from "nsh";
import { FileUpload } from "ely/shadcn";
import { copy } from "../copy/files";
import { Section } from "../section";

const c = copy.fileupload;
const LABELS = [c.choose, c.empty, c.hint, c.remove_a11y, c.too_large, c.count, c.units];
const LIMIT = 25 * 1024 * 1024;

/** 0245 FileUpload: the key opens the system's picker; an oversize file is struck through; a removed row folds away. */
export function Demo() {
  const files = signal(c.files.split(" | "));
  const sizes = signal([3_880_000, 2_140, 31_500_000]);
  const choose = async () => {
    const picked = await Picker.pickFiles({ multiple: true, maxSize: LIMIT });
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
        <View class="gap-6">
          <FileUpload label={c.label} files={files()} sizes={sizes()} limit={LIMIT} labels={LABELS} onChoose={choose} onRemove={({ index }) => remove(index)} />
          <FileUpload label={c.label} files={files()} sizes={sizes()} limit={LIMIT} labels={LABELS} variant="compact" onChoose={choose} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          <FileUpload label={c.label} labels={LABELS} variant="compact" size="small" onChoose={choose} />
          <FileUpload label={c.label} labels={LABELS} variant="compact" size="large" onChoose={choose} />
        </View>
      </Section>
    </View>
  );
}
