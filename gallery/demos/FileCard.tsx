import { signal, Text, View } from "nsh";
import { FileCard } from "ely/shadcn";
import { Grid } from "../../ely/aliases";
import panel from "../assets/site-launch.webp?url";
import { copy } from "../copy/files";
import { fill } from "../copy/shared";
import { Section } from "../section";

const c = copy.filecard;
const LABELS = [c.open_a11y, c.download_a11y, c.remove_a11y, copy.units];
const KINDS = c.kinds.split(" | ");
const FILES = [
  { name: "usage-report.pdf", kind: KINDS[0], bytes: 2_310_000, modified: "Oct 28, 2026" },
  { name: "hero-image.png", kind: KINDS[1], bytes: 1_420_000, modified: "Nov 4, 2026", src: panel },
  { name: "assets-backup.zip", kind: KINDS[2], bytes: 31_500_000, modified: "Nov 1, 2026" },
];

/** 0248 FileCard: a picture or the extension over the words, or a small one beside them. */
export function Demo() {
  const [cards, rows, done] = [signal(FILES), signal(FILES.slice(0, 2)), signal("")];
  const show = (files: typeof cards, variant?: "row") =>
    files().map((file) => (
      <FileCard
        {...file}
        labels={LABELS}
        variant={variant}
        onOpen={() => done.set(fill(c.open_a11y, { name: file.name }))}
        onDownload={() => done.set(fill(c.download_a11y, { name: file.name }))}
        onRemove={() => files.set(files().filter((other) => other !== file))}
      />
    ));
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <Grid columns={3} size="large">
          {show(cards)}
        </Grid>
        <View class="w-full max-w-md gap-4 pt-3">{show(rows, "row")}</View>
      </Section>
      {done() ? <Text class="text-sm text-muted-foreground">{done()}</Text> : null}
    </View>
  );
}
