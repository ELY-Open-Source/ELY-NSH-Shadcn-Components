import { View } from "nsh";
import { SurveyQuestion } from "ely/shadcn";
import { copy, fill } from "../copy/forms";
import { Section } from "../section";

const ONE = copy.survey.single_options.split(" | ");
const MANY = copy.survey.multi_options.split(" | ");
const ENDS = [copy.survey.scale_low, copy.survey.scale_high];
const progress = (n: number) => fill(copy.survey.progress, { n, total: 3 });

/** 0139 SurveyQuestion: one answer, several answers or a scale. */
export function Demo() {
  return (
    <View class="w-full max-w-lg gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-10">
          <SurveyQuestion question={copy.survey.single} options={ONE} progress={progress(1)} required={copy.survey.required} value={[1]} />
          <SurveyQuestion question={copy.survey.multi} options={MANY} progress={progress(2)} value={[0, 2]} variant="multi" />
          <SurveyQuestion question={copy.survey.scale} options={ENDS} progress={progress(3)} value={[3]} variant="scale" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <SurveyQuestion question={copy.survey.scale} options={ENDS} progress={progress(3)} required={copy.survey.required} error={copy.survey.required_error} invalid variant="scale" />
      </Section>
    </View>
  );
}
