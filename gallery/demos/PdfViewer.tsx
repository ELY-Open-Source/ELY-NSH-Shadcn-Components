import { View } from "nsh";
import { PdfViewer } from "ely/shadcn";
import page1 from "../assets/invoice-1.webp?url";
import page2 from "../assets/invoice-2.webp?url";
import page3 from "../assets/invoice-3.webp?url";
import page4 from "../assets/invoice-4.webp?url";
import { copy } from "../copy/files";
import { Section } from "../section";

const v = copy.pdfviewer;
const LABELS = [v.page, v.prev_a11y, v.next_a11y, v.zoom_in_a11y, v.zoom_out_a11y, v.fit, v.loading, v.error_title, v.error_body, v.thumbs_a11y];
const PAGES = [page1, page2, page3, page4];
const RATIO = 3 / 4;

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
