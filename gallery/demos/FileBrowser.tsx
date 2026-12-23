import { signal, Text, View } from "nsh";
import { FileBrowser } from "ely/shadcn";
import { copy } from "../copy/files";
import { fill } from "../copy/shared";
import { Section } from "../section";

const b = copy.filebrowser;
const LABELS = [b.columns, b.up_a11y, b.list_a11y, b.grid_a11y, b.empty, copy.units];
const KINDS = b.kinds.split(" | ");

/** What each folder holds: its folders, and its files by name, size, date and kind. */
const TREE: Record<string, { folders: string[]; rows: string[][] }> = {
  "acme-web": { folders: ["public"], rows: [] },
  public: {
    folders: ["fonts", "images"],
    rows: [
      ["favicon.svg", "1204", "Nov 4, 2026", KINDS[0]],
      ["robots.txt", "68", "Oct 12, 2026", KINDS[1]],
      ["redirects.json", "2140", "Oct 12, 2026", KINDS[2]],
      ["404.html", "3180", "Oct 28, 2026", KINDS[5]],
      ["product-tour.mp4", "41200000", "Nov 3, 2026", KINDS[3]],
    ],
  },
  fonts: { folders: [], rows: [["geist-variable.woff2", "57344", "Sep 30, 2026", KINDS[4]]] },
  images: { folders: [], rows: [] },
};

/** 0250 FileBrowser: a folder opens, the path leads back up, and the two buttons switch rows and tiles. */
export function Demo() {
  const done = signal("");
  const browser = (variant?: "grid") => {
    const path = signal(["acme-web", "public"]);
    const here = () => TREE[path()[path().length - 1]];
    return (
      <FileBrowser
        label={b.label}
        path={path()}
        folders={here().folders}
        rows={here().rows}
        labels={LABELS}
        variant={variant}
        onEnter={({ index }) => path.set([...path(), here().folders[index]])}
        onOpen={({ index }) => done.set(fill(copy.filelist.open_a11y, { name: here().rows[index][0] }))}
        onNavigate={({ depth }) => path.set(path().slice(0, depth))}
      />
    );
  };
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-8">
          {browser()}
          {browser("grid")}
        </View>
      </Section>
      {done() ? <Text class="text-sm text-muted-foreground">{done()}</Text> : null}
    </View>
  );
}
