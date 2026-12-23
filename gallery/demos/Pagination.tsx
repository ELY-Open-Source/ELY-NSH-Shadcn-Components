import { signal, Text, View } from "nsh";
import { Pagination } from "ely/shadcn";
import { copy, fill } from "../copy/links";
import { Section } from "../section";

const DEPLOYMENTS = 237;
const PER_PAGE = 10;
const PAGES = Math.ceil(DEPLOYMENTS / PER_PAGE);

/** 0112 Pagination: numbered pages, or a compact pager beside what the page shows. */
export function Demo() {
  const page = signal(5);
  const pager = (variant?: "compact") => (
    <Pagination
      page={page()}
      total={PAGES}
      label={copy.pages.label}
      previous={copy.pages.prev_a11y}
      next={copy.pages.next_a11y}
      pageLabel={copy.pages.page_a11y}
      ellipsis={copy.pages.ellipsis_a11y}
      variant={variant}
      onChange={({ page: to }) => page.set(to)}
    />
  );
  const rows = () => fill(copy.pages.caption, { from: (page() - 1) * PER_PAGE + 1, to: Math.min(page() * PER_PAGE, DEPLOYMENTS), total: DEPLOYMENTS });
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-8">
          {pager()}
          <View class="flex-row flex-wrap items-center justify-between gap-3">
            <Text class="text-sm tabular-nums text-muted-foreground">{rows()}</Text>
            <View>{pager("compact")}</View>
          </View>
        </View>
      </Section>
    </View>
  );
}
