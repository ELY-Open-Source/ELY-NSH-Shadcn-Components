import { View } from "nsh";
import { SwipeActions } from "ely/shadcn";
import { copy } from "../copy/mobile";
import { Section } from "../section";

const PROJECTS = ["acme-web", "docs", "checkout", "status-page"];
const DETAILS = copy.swipe.details.split(" | ");
const LABELS = [copy.swipe.leading, ...copy.swipe.trailing.split(" | "), copy.swipe.removed, copy.swipe.undo];

/** 0294 SwipeActions: drag a row to either side; far enough left deletes it. */
export function Demo() {
  const phone = (variant?: "rounded") => (
    <View class="h-96 w-full max-w-sm overflow-hidden rounded-xl border border-border bg-background">
      <SwipeActions label={copy.swipe.label} titles={PROJECTS} details={DETAILS} labels={LABELS} variant={variant} />
    </View>
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {phone()}
          {phone("rounded")}
        </View>
      </Section>
    </View>
  );
}
