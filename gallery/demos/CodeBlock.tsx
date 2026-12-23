import { View } from "nsh";
import { CodeBlock } from "ely/shadcn";
import { copy } from "../copy/typography";
import { Section } from "../section";

/** 0064 CodeBlock: lines scan in under an ink header; marked lines sit on the vermilion rail. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6 w-full max-w-96">
          <CodeBlock code={copy.codeblock.code} title={copy.codeblock.title} copy={copy.codeblock.copy} marked={[3, 6]} />
          <CodeBlock code={copy.codeblock.code} copy={copy.codeblock.copy} variant="bare" />
        </View>
      </Section>
    </View>
  );
}
