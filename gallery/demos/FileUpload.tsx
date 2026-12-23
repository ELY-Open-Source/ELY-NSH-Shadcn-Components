import { Picker, signal, type Signal, View } from "nsh";
import { FileUpload, type FileUploadProps } from "ely/shadcn";
import { copy } from "../copy/files";
import { Section } from "../section";

const f = copy.fileupload;
const LABELS = [f.choose, f.empty, f.hint, f.remove_a11y, f.too_large, f.count, copy.units];
const LIMIT = 25 * 1024 * 1024;
const TYPES = ["csv", "json", "zip"];
const SIZES = ["small", "default", "large"] as const;

/** 0245 FileUpload: the button opens the system's picker; a file over the limit says so. */
export function Demo() {
  const files = signal([
    { name: "customers.csv", size: 3_880_000 },
    { name: "redirects.json", size: 2_140 },
    { name: "assets-backup.zip", size: 31_500_000 },
  ]);
  const chosen = SIZES.map(() => signal<{ name: string; size: number }[]>([]));
  const field = (files: Signal<{ name: string; size: number }[]>, look: Partial<FileUploadProps>) => (
    <FileUpload
      label={f.label}
      files={files().map((file) => file.name)}
      sizes={files().map((file) => file.size)}
      limit={LIMIT}
      labels={LABELS}
      {...look}
      onChoose={async () => {
        const picked = await Picker.pickFiles({ multiple: true, maxSize: LIMIT, filters: [{ name: f.label, extensions: TYPES }] });
        const taken = picked.filter(({ name }) => TYPES.includes(name.split(".").pop()!.toLowerCase()));
        files.set([...files(), ...taken.map(({ name, size }) => ({ name, size }))]);
      }}
      onRemove={({ index }) => files.set(files().filter((_, i) => i !== index))}
    />
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-md gap-8">
          {field(files, {})}
          {field(files, { variant: "compact" })}
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="w-full max-w-md gap-6">
          {SIZES.map((size, i) => field(chosen[i], { variant: "compact", size }))}
        </View>
      </Section>
    </View>
  );
}
