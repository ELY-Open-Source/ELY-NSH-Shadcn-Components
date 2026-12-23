import { Picker, signal, View } from "nsh";
import { Dropzone, FileList } from "ely/shadcn";
import { copy } from "../copy/files";
import { Section } from "../section";

const z = copy.dropzone;
const l = copy.filelist;
const LABELS = [z.title, z.body, z.active, z.browse, z.rejected, z.hint];
const LIST = [l.open_a11y, l.remove_a11y, l.empty_title, l.empty_body, l.count, copy.units];
const ACCEPT = ["csv", "json", "zip"];

/** 0246 Dropzone: drag files over it, or browse for them; what it takes is listed under it. */
export function Demo() {
  const files = signal<string[]>([]);
  const add = (names: string[]) => files.set([...files(), ...names.map((name) => decodeURIComponent(name.split("/").pop() ?? name))]);
  const browse = async () => add((await Picker.pickFiles({ multiple: true })).map((file) => file.name));
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <Dropzone label={z.label} labels={LABELS} accept={ACCEPT} onDrop={({ files: dropped }) => add(dropped)} onBrowse={browse} />
          <Dropzone label={z.label} labels={LABELS} accept={ACCEPT} variant="row" onDrop={({ files: dropped }) => add(dropped)} onBrowse={browse} />
          {files().length > 0 ? (
            <FileList label={l.label} files={files()} labels={LIST} onRemove={({ index }) => files.set(files().filter((_, i) => i !== index))} />
          ) : null}
        </View>
      </Section>
    </View>
  );
}
