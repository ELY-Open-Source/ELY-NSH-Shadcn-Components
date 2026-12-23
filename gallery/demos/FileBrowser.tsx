import { signal, View } from "nsh";
import { FileBrowser } from "ely/shadcn";
import { copy } from "../copy/files";
import { Section } from "../section";

const b = copy.filebrowser;
const LABELS = [b.columns, b.up_a11y, b.list_a11y, b.grid_a11y, b.empty, copy.fileupload.units];
const ROOT = b.path.split(" | ");
const FOLDERS = b.folders.split(" | ");
const KINDS = b.kinds.split(" | ");
const WHEN = copy.filelist.modified.split(" | ");
const SIZES = ["41200000", "2140", "880", "88300", "1420000"];
const ROWS = b.files.split(" | ").map((name, i) => [name, SIZES[i], WHEN[i], KINDS[i]]);

/** 0250 FileBrowser: open a folder and the listing slides in from the right; climb back and it slides from the left. */
export function Demo() {
  const path = signal(ROOT);
  const inside = () => path().length > ROOT.length;
  const browser = (variant?: "grid") => (
    <FileBrowser
      label={b.label}
      path={path()}
      folders={inside() ? [] : FOLDERS}
      rows={inside() ? [] : ROWS}
      labels={LABELS}
      variant={variant}
      onEnter={({ index }) => path.set([...path(), FOLDERS[index]])}
      onNavigate={({ depth }) => path.set(path().slice(0, Math.max(1, depth)))}
    />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {browser()}
          {browser("grid")}
        </View>
      </Section>
    </View>
  );
}
