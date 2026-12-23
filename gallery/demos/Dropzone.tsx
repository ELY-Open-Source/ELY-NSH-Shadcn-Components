import { Picker, View, signal } from "nsh";
import { Dropzone, FileList } from "ely/shadcn";
import { copy } from "../copy/files";
import { Section } from "../section";

const d = copy.dropzone;
const LABELS = [d.title, d.body, d.active, d.browse, d.rejected, d.hint];
const ACCEPT = ["wav", "toml", "json", "bin"];
const l = copy.filelist;
const LIST = [l.open_a11y, l.remove_a11y, l.empty_title, l.empty_body, l.count, copy.fileupload.units];

/** 0246 Dropzone: drag files over it on a desktop; the marks spread, the formats light in turn, a drop pulses the frame. */
export function Demo() {
  const files = signal<string[]>([]);
  const add = (names: string[]) => files.set([...files(), ...names.map((n) => decodeURIComponent(n.split("/").pop() ?? n))]);
  const browse = async () => add((await Picker.pickFiles({ multiple: true })).map((f) => f.name));
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <Dropzone label={d.label} labels={LABELS} accept={ACCEPT} onDrop={({ files: f }) => add(f)} onBrowse={browse} />
          <Dropzone label={d.label} labels={LABELS} accept={ACCEPT} variant="strip" onDrop={({ files: f }) => add(f)} onBrowse={browse} />
          <FileList label={l.label} files={files()} labels={LIST} variant="compact" onRemove={({ index }) => files.set(files().filter((_, k) => k !== index))} />
        </View>
      </Section>
    </View>
  );
}
