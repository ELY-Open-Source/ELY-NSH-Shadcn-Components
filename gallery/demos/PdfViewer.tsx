import { View } from "nsh";
import { PdfViewer } from "ely/shadcn";
import take1 from "../assets/take1.png?url";
import take2 from "../assets/take2.png?url";
import take3 from "../assets/take3.png?url";
import take4 from "../assets/take4.png?url";
import panel from "../assets/panel.png?url";
import { copy } from "../copy/files";
import { Section } from "../section";

const v = copy.pdfviewer;
const LABELS = [v.page, v.prev_a11y, v.next_a11y, v.zoom_in_a11y, v.zoom_out_a11y, v.fit, v.loading, v.error_title, v.error_body, v.thumbs_a11y];
const PAGES = [panel, take1, take2, take3, take4];

/** 0252 PdfViewer: pages come from the app as pictures; zoom snaps the width and eases the scale; the rail marks the page in view. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <PdfViewer label={v.label} pages={PAGES} ratio={1.33} labels={LABELS} />
          <PdfViewer label={v.label} pages={PAGES} ratio={1.33} labels={LABELS} variant="single" />
          <PdfViewer label={v.label} labels={LABELS} variant="single" />
        </View>
      </Section>
    </View>
  );
}
