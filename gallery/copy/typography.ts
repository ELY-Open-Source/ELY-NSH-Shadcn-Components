// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  heading: {
    section: "Production domains",
    title: "Deployments",
    display: "Deploy from every branch",
  },
  label: {
    required: "Required",
    name: "Project name",
    memory: "Function memory",
    unit: "MB",
    region: "Primary region",
  },
  caption: {
    index: "Figure 1",
    text: "95th percentile response time across four regions over the last 24 hours.",
    note: "Usage counters reset on the first day of each billing cycle at UTC.",
  },
  code: {
    before: "Run",
    after: "to build and promote the current branch to production.",
    commit: "Commit",
    branch: "Branch",
  },
  codeblock: {
    copy: "Copy code",
  },
  textlink: {
    inline: "password protection",
    before: "Anyone with a preview URL can open it unless you enable",
    after: "in project settings.",
    external: "Deployment docs",
  },
  blockquote: {
    text: "Reviewing every pull request on its own preview URL cut our release bugs in half. Design and engineering sign off on the exact build before it merges.",
    cite: "{name}, Staff Engineer at Acme",
    pull: "Small, frequent releases keep deployments predictable and easy to roll back.",
  },
  truncate: {
    text: "CLI 4.8 adds incremental caching for monorepo builds, cutting repeat times when only one workspace changes. Environment variables can now be pulled directly into a local file with a single command. The deploy output shows regional build durations alongside asset sizes for each route. Log streaming supports filtering by status code and function name directly from the terminal. Projects on Node.js 22 are detected automatically during setup.",
    more: "Show more",
    less: "Show less",
  },
  highlight: {
    query: "domain",
    label: "Search documentation",
    placeholder: "Search docs...",
    clear: "Clear search",
    items: "Domain verification and DNS records | Assign a custom domain to production | Configure wildcard domain redirects",
  },
  time: {
    units: "Just now | {n}s ago | {n}m ago | {n}h ago | {n}d ago",
    deployed: "Last deployed",
    created: "Created",
  },
  text: {
    lead: "Every pull request builds into an isolated preview deployment.",
    body: "Push to any branch and the platform assigns a dedicated preview URL within seconds. Share the link with teammates to verify layout, routing, and API changes before merging to main.",
    muted: "Last updated 2 hours ago.",
  },
  kbd: {
    menu: "Open command menu",
    search: "Search deployments",
    logs: "Toggle log panel",
  },
  numdisplay: {
    visitors: "Visitors",
    latency: "P95 latency",
    ms: "ms",
    traffic: "Weekly traffic",
    errors: "Error rate",
    refresh: "Refresh",
  },
  readout: {
    requests: "Requests",
    rate: "req/s",
    latency: "Latency",
    ms: "ms",
    memory: "Memory",
    mb: "MB",
  },
};
