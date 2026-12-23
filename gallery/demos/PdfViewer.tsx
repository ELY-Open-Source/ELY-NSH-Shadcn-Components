import { View } from "nsh";
import { PdfViewer } from "ely/shadcn";
import take1 from "../assets/take1.png?url";
import take2 from "../assets/take2.png?url";
import take3 from "../assets/take3.png?url";
import take4 from "../assets/take4.png?url";
import { copy } from "../copy/files";
import { Section } from "../section";

const v = copy.pdfviewer;
const LABELS = [v.page, v.prev_a11y, v.next_a11y, v.zoom_in_a11y, v.zoom_out_a11y, v.fit, v.loading, v.error_title, v.error_body, v.thumbs_a11y];
const PAGES = [take1, take2, take3, take4];
const RATIO = 4 / 3;

/** 0252 PdfViewer: the app draws each page as a picture; every page in one scroll, or one at a time. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-8">
          <PdfViewer label={v.label} pages={PAGES} ratio={RATIO} labels={LABELS} />
          <PdfViewer label={v.label} pages={PAGES} ratio={RATIO} labels={LABELS} variant="single" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <PdfViewer label={v.label} labels={LABELS} variant="single" />
      </Section>
    </View>
  );
}
