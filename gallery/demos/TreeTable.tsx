import { View } from "nsh";
import { TreeTable } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const COLUMNS = copy.treetable.columns.split(" | ");
const [PRODUCTION, PREVIEW] = copy.table.environments.split(" | ");
const USAGE = [
  { depth: 0, cells: ["acme", "1,284,300", "96.4 GB"] },
  { depth: 1, cells: ["acme-web", "1,021,800", "78.1 GB"] },
  { depth: 2, cells: [PRODUCTION, "983,200", "74.9 GB"] },
  { depth: 2, cells: [PREVIEW, "38,600", "3.2 GB"] },
  { depth: 1, cells: ["acme-api", "262,500", "18.3 GB"] },
  { depth: 2, cells: [PRODUCTION, "251,000", "17.6 GB"] },
  { depth: 2, cells: [PREVIEW, "11,500", "0.7 GB"] },
  { depth: 0, cells: ["globex", "41,120", "2.8 GB"] },
];
const FILES = [
  { depth: 0, name: "app" },
  { depth: 1, name: "api" },
  { depth: 2, name: "checkout.ts" },
  { depth: 2, name: "deployments.ts" },
  { depth: 1, name: "layout.tsx" },
  { depth: 1, name: "page.tsx" },
  { depth: 0, name: "public" },
  { depth: 1, name: "logo.svg" },
  { depth: 0, name: "config.json" },
];

/** 0144 TreeTable, with 0150 Tree as its outline variant: a chevron folds the rows under it. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="gap-8">
          <TreeTable label={copy.treetable.label} columns={COLUMNS} rows={USAGE.map((row) => row.cells)} depths={USAGE.map((row) => row.depth)} />
          <View class="w-full max-w-64">
            <TreeTable label={copy.treeview.label} rows={FILES.map((file) => [file.name])} depths={FILES.map((file) => file.depth)} variant="outline" />
          </View>
        </View>
      </Section>
    </View>
  );
}
