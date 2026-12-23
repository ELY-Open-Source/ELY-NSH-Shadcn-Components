import { View } from "nsh";
import { FileCard } from "ely/shadcn";
import panel from "../assets/panel.png?url";
import { copy } from "../copy/files";
import { Section } from "../section";

const f = copy.filecard;
const LABELS = [f.open_a11y, f.download_a11y, f.remove_a11y, copy.fileupload.units];

/** 0248 FileCard: hover folds the corner and rules the card; the keys download and remove. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          <View class="flex-row flex-wrap gap-4">
            <View class="flex-1"><FileCard name={f.name} kind={f.kind} bytes={41_200_000} modified={f.modified} labels={LABELS} /></View>
            <View class="flex-1"><FileCard name={copy.attachmentbar.files.split(" | ")[2]} kind={copy.filepreview.kinds.split(" | ")[0]} bytes={1_420_000} modified={f.modified} src={panel} labels={LABELS} /></View>
          </View>
          <FileCard name={f.name} kind={f.kind} bytes={41_200_000} modified={f.modified} labels={LABELS} variant="row" />
        </View>
      </Section>
    </View>
  );
}
