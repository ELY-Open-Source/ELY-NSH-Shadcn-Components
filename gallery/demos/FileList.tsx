import { signal, Text, View } from "nsh";
import { FileList } from "ely/shadcn";
import { copy } from "../copy/files";
import { fill } from "../copy/shared";
import { Section } from "../section";

const l = copy.filelist;
const LABELS = [l.open_a11y, l.remove_a11y, l.empty_title, l.empty_body, l.count, copy.units];

/** 0247 FileList: a row opens its file, the button beside it deletes it; long names keep their extension. */
export function Demo() {
  const files = signal([
    { name: "index.html", size: 18_420, modified: "Nov 4, 2026" },
    { name: "hero-image.png", size: 1_420_000, modified: "Nov 4, 2026" },
    { name: "product-tour.mp4", size: 41_200_000, modified: "Nov 3, 2026" },
    { name: "quarterly-usage-report-for-the-platform-team-and-finance-2026.pdf", size: 2_310_000, modified: "Oct 28, 2026" },
    { name: "redirects.json", size: 2_140, modified: "Oct 12, 2026" },
  ]);
  const done = signal("");
  const list = (variant?: "compact") => (
    <FileList
      label={l.label}
      files={files().map((file) => file.name)}
      sizes={files().map((file) => file.size)}
      modified={files().map((file) => file.modified)}
      labels={LABELS}
      variant={variant}
      onOpen={({ index }) => done.set(fill(l.open_a11y, { name: files()[index].name }))}
      onRemove={({ index }) => files.set(files().filter((_, i) => i !== index))}
    />
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-8">
          {list()}
          <View class="w-full max-w-sm">{list("compact")}</View>
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <FileList label={l.label} labels={LABELS} />
      </Section>
      {done() ? <Text class="text-sm text-muted-foreground">{done()}</Text> : null}
    </View>
  );
}
