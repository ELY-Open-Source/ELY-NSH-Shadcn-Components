import { View } from "nsh";
import { CodeBlock } from "ely/shadcn";
import { copy } from "../copy/typography";
import { Section } from "../section";

const ROUTE = `export async function GET(request: Request) {
  const { searchParams } = new URL(request.url);
  const project = searchParams.get("project");
  const deployments = await db.deployments.findMany({
    where: { project, state: "ready" },
    orderBy: { createdAt: "desc" },
    take: 20,
  });
  return Response.json(deployments);
}`;

const CONFIG = `name = "acme-web"
region = "iad1"

[build]
command = "pnpm build"
output = "dist"

[functions]
memory = 1024
max_duration = 30`;

const SCRIPT = `pnpm install --frozen-lockfile
pnpm test
ely deploy --prod --region iad1`;

/** 0064 CodeBlock: a file with the lines that matter shaded, or the code alone, highlighted by its title. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-xl gap-6">
          <CodeBlock code={ROUTE} title="api/deployments.ts" copy={copy.codeblock.copy} marked={[5, 6, 7]} />
          <CodeBlock code={CONFIG} title="ely.toml" copy={copy.codeblock.copy} marked={[9]} />
          <CodeBlock code={SCRIPT} title="deploy.sh" copy={copy.codeblock.copy} variant="bare" />
        </View>
      </Section>
    </View>
  );
}
