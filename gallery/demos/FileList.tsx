import { signal, View } from "nsh";
import { FileList } from "ely/shadcn";
import { copy } from "../copy/files";
import { Section } from "../section";

const l = copy.filelist;
const LABELS = [l.open_a11y, l.remove_a11y, l.empty_title, l.empty_body, l.count, copy.fileupload.units];
const SIZES = [41_200_000, 38_900_000, 52_400_000, 2_140, 88_300, 1_420_000];

/** 0247 FileList: rows slide in; hover rules the row; the bin removes; the empty folder shows its plate. */
export function Demo() {
  const files = signal(l.files.split(" | "));
  const sizes = signal(SIZES);
  const modified = signal(l.modified.split(" | "));
  const remove = (i: number) => {
    files.set(files().filter((_, k) => k !== i));
    sizes.set(sizes().filter((_, k) => k !== i));
    modified.set(modified().filter((_, k) => k !== i));
  };
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <FileList label={l.label} files={files()} sizes={sizes()} modified={modified()} labels={LABELS} onRemove={({ index }) => remove(index)} />
          <FileList label={l.label} files={files()} sizes={sizes()} modified={modified()} labels={LABELS} variant="compact" onRemove={({ index }) => remove(index)} />
          <FileList label={l.label} labels={LABELS} />
        </View>
      </Section>
    </View>
  );
}
