import { View } from "nsh";
import { CodeEditor } from "ely/shadcn";
import { copy } from "../copy/editors";
import { Section } from "../section";

const { label } = copy.codeeditor;
const labels = (language: string) => [copy.codeeditor.position, language, copy.codeeditor.copy_a11y, copy.codeeditor.copied];

const ROUTE = `export async function GET(request: Request) {
  const project = new URL(request.url).searchParams.get("project");
  const deployments = await db.deployments.findMany({
    where: { project, state: "ready" },
    take: 20,
  });
  return Response.json(deployments);
}`;

const WORKER = `use worker::{Context, Env, Request, Response, Result, event};

/// Counts a request, then passes it on to the origin.
#[event(fetch)]
async fn fetch(request: Request, env: Env, _: Context) -> Result<Response> {
    let region = env.var("REGION")?.to_string();
    let hits = env.kv("HITS")?;
    let count = hits.get(&region).text().await?;
    let count: u64 = count.and_then(|n| n.parse().ok()).unwrap_or(0);
    hits.put(&region, count + 1)?.execute().await?;
    env.service("ORIGIN")?.fetch_request(request).await
}`;

/** 0257 CodeEditor: a file in its card, or the code alone, highlighted by the file name. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.looks.default}>
        <CodeEditor label={label} value={ROUTE} filename="api/deployments.ts" labels={labels("TypeScript")} size="small" />
      </Section>
      <Section title={copy.looks.bare}>
        <CodeEditor label={label} value={ROUTE} filename="api/deployments.ts" labels={labels("TypeScript")} variant="bare" size="small" />
      </Section>
      <Section title={copy.sections.sizes}>
        <CodeEditor label={label} value={WORKER} filename="src/worker.rs" labels={labels("Rust")} />
      </Section>
    </View>
  );
}
