import { Picker, signal, Text, View } from "nsh";
import { Dropzone, FileList } from "ely/shadcn";
import { copy } from "../copy/files";
import { fill } from "../copy/shared";
import { Section } from "../section";

const z = copy.dropzone;
const l = copy.filelist;
const LABELS = [z.title, z.body, z.active, z.browse, z.rejected, z.hint];
const LIST = ["", l.remove_a11y, l.empty_title, l.empty_body, l.count, copy.units];
const ACCEPT = ["csv", "json", "zip"];
const LIMIT = 25 * 1024 * 1024;

/** The name in a dropped `file:` URL; the web hands over plain names. */
const nameOf = (file: string) => (file.startsWith("file://") ? decodeURIComponent(file.split("/").pop()!) : file);

/** 0246 Dropzone: drag files over it, or browse for them; what it takes is listed under it. */
export function Demo() {
  const files = signal<string[]>([]);
  const large = signal<string[]>([]);
  const add = (names: string[]) => files.set([...files(), ...names]);
  const browse = async () => {
    const picked = await Picker.pickFiles({ multiple: true, maxSize: LIMIT, filters: [{ name: z.label, extensions: ACCEPT }] });
    const taken = picked.filter(({ name }) => ACCEPT.some((type) => name.toLowerCase().endsWith(`.${type}`)));
    large.set(taken.filter(({ status }) => status === "tooLarge").map(({ name }) => name));
    add(taken.filter(({ status }) => status === "read").map(({ name }) => name));
  };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <Dropzone label={z.label} labels={LABELS} accept={ACCEPT} onDrop={({ files: dropped }) => add(dropped.map(nameOf))} onBrowse={browse} />
          <Dropzone label={z.label} labels={LABELS} accept={ACCEPT} variant="row" onDrop={({ files: dropped }) => add(dropped.map(nameOf))} onBrowse={browse} />
          {large().map((name) => (
            <Text class="text-sm text-destructive">{fill(copy.fileupload.too_large, { name, limit: "25 MB" })}</Text>
          ))}
          {files().length > 0 ? (
            <FileList label={l.label} files={files()} labels={LIST} onRemove={({ index }) => files.set(files().filter((_, i) => i !== index))} />
          ) : null}
        </View>
      </Section>
    </View>
  );
}
