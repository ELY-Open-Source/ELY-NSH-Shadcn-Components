import { View } from "nsh";
import { InlineConfirm } from "ely/shadcn";
import { copy, fill } from "../copy/overlays";
import { Section } from "../section";

const PROJECT = "acme-web";

/** 0197 InlineConfirm: a deletion and a release that ask once more in place, and the three heights. */
export function Demo() {
  const remove = (size?: "small" | "large") => (
    <InlineConfirm
      action={copy.inlineconfirm.action}
      prompt={fill(copy.inlineconfirm.prompt, { name: PROJECT })}
      confirm={copy.inlineconfirm.confirm}
      cancel={copy.inlineconfirm.cancel}
      done={copy.inlineconfirm.done}
      size={size}
    />
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          {remove()}
          <InlineConfirm
            action={copy.inlineconfirm.publish_action}
            prompt={copy.inlineconfirm.publish_prompt}
            confirm={copy.inlineconfirm.publish_confirm}
            cancel={copy.inlineconfirm.cancel}
            done={copy.inlineconfirm.publish_done}
            variant="primary"
          />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          {remove("small")}
          {remove()}
          {remove("large")}
        </View>
      </Section>
    </View>
  );
}
