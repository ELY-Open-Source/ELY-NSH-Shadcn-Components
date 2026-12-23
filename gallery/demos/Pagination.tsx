import { signal, Text, View } from "nsh";
import { Pagination } from "ely/shadcn";
import { copy, fill } from "../copy/links";
import { Section } from "../section";

const TOTAL = 24;

/** 0112 Pagination: the current cell's vermilion bar drops in; the compact pager fills its strip as pages advance. */
export function Demo() {
  const page = signal(5);
  const pager = (variant?: "compact") => (
    <Pagination
      page={page()}
      total={TOTAL}
      label={copy.pages.label}
      previous={copy.pages.prev_a11y}
      next={copy.pages.next_a11y}
      pageLabel={copy.pages.page_a11y}
      ellipsis={copy.pages.ellipsis_a11y}
      variant={variant}
      onChange={({ page: to }) => page.set(to)}
    />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-4">
          {pager()}
          {pager("compact")}
        </View>
      </Section>
      <Text class="font-mono text-xs text-muted-foreground">{fill(copy.pages.caption, { n: page(), total: TOTAL })}</Text>
    </View>
  );
}
