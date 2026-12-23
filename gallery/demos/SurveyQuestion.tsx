import { signal, View } from "nsh";
import { Button, SurveyQuestion } from "ely/shadcn";
import { copy, fill } from "../copy/forms";
import { Section } from "../section";

const TOTAL = 3;

/** 0139 SurveyQuestion: a chosen row's rail draws down, the scale's carriage slides; a missing answer shakes. */
export function Demo() {
  const single = signal<number[]>([]);
  const tried = signal(false);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-8">
          <SurveyQuestion
            question={copy.survey.single}
            options={copy.survey.single_options.split(" | ")}
            progress={fill(copy.survey.progress, { n: 1, total: TOTAL })}
            required={copy.survey.required}
            error={copy.survey.required_error}
            invalid={tried() && single().length === 0}
            value={single()}
            onChange={({ value }) => single.set(value)}
          />
          <SurveyQuestion question={copy.survey.multi} options={copy.survey.multi_options.split(" | ")} progress={fill(copy.survey.progress, { n: 2, total: TOTAL })} variant="multi" />
          <SurveyQuestion question={copy.survey.scale} options={[copy.survey.scale_low, copy.survey.scale_high]} progress={fill(copy.survey.progress, { n: 3, total: TOTAL })} variant="scale" />
        </View>
      </Section>
      <Button label={copy.wizard.next} variant="primary" onPress={() => tried.set(true)} />
    </View>
  );
}
