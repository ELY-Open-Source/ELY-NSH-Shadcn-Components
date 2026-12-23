import { View } from "nsh";
import { FileCard } from "ely/shadcn";
import { Grid } from "../../ely/aliases";
import panel from "../assets/site-launch.webp?url";
import { copy } from "../copy/files";
import { Section } from "../section";

const c = copy.filecard;
const LABELS = [c.open_a11y, c.download_a11y, c.remove_a11y, copy.units];
const KINDS = c.kinds.split(" | ");

/** 0248 FileCard: a picture or the extension over the words, or a small one beside them. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <Grid columns={3} size="large">
          <FileCard name="usage-report.pdf" kind={KINDS[0]} bytes={2_310_000} modified="Oct 28, 2026" labels={LABELS} />
          <FileCard name="hero-image.png" kind={KINDS[1]} bytes={1_420_000} modified="Nov 4, 2026" src={panel} labels={LABELS} />
          <FileCard name="assets-backup.zip" kind={KINDS[2]} bytes={31_500_000} modified="Nov 1, 2026" labels={LABELS} />
        </Grid>
        <View class="w-full max-w-md gap-4 pt-3">
          <FileCard name="usage-report.pdf" kind={KINDS[0]} bytes={2_310_000} modified="Oct 28, 2026" labels={LABELS} variant="row" />
          <FileCard name="hero-image.png" kind={KINDS[1]} bytes={1_420_000} modified="Nov 4, 2026" src={panel} labels={LABELS} variant="row" />
        </View>
      </Section>
    </View>
  );
}
