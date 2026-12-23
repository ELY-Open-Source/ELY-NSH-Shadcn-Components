import { View } from "nsh";
import { FilePreview } from "ely/shadcn";
import panel from "../assets/panel.png?url";
import scope from "../assets/scope.mp4";
import { copy } from "../copy/files";
import { Section } from "../section";

const p = copy.filepreview;
const LABELS = [p.kinds, p.unsupported_title, p.unsupported_body, p.download];
const TEXT = copy.filebrowser.files.split(" | ")[1];
const IMAGE = copy.attachmentbar.files.split(" | ")[2];
const BINARY = copy.uploadprogress.files.split(" | ")[1];

/** 0251 FilePreview: text prints in under its gutter; pictures and clips show in place; other files get the stamped plate. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          <FilePreview label={p.label} name={TEXT} text={p.text_sample} labels={LABELS} />
          <FilePreview label={p.label} name={IMAGE} src={panel} labels={LABELS} variant="plate" />
          <FilePreview label={p.label} name="scope.mp4" src={scope} labels={LABELS} />
          <FilePreview label={p.label} name={BINARY} labels={LABELS} variant="plate" />
        </View>
      </Section>
    </View>
  );
}
