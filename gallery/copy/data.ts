// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  table: {
    label: "Deployments",
    columns: "Deployment | Project | Environment | Build (s) | Requests",
    environments: "Production | Preview",
    sort_a11y: "Sort by {column}",
    empty: "No deployments yet.",
  },
  vtable: {
    label: "Request log",
    columns: "Time | Method | Path | Status | Duration (ms)",
    count: "{n} rows",
  },
  edittable: {
    label: "Project limits",
    columns: "Limit | Value | Unit",
    rows: "Function timeout / 60 / seconds | Memory / 1024 / MB | Concurrent builds / 3 / builds | Log retention / 30 / days",
    edit_a11y: "Edit {cell}",
    invalid: "Enter a number.",
  },
  treetable: {
    label: "Usage by project",
    columns: "Name | Requests | Bandwidth",
  },
  pivot: {
    label: "Bandwidth in GB by region and month",
    row_field: "Region",
    column_field: "Month",
    columns: "Sep | Oct | Nov | Dec",
    total: "Total",
  },
  list: {
    label: "Projects",
    descriptions: "Deployed 2 minutes ago from main | Deployed 1 hour ago from feat/search | Build failed 3 hours ago on fix/cache | Deployed yesterday from main | No deployments yet",
    empty: "No projects yet.",
  },
  vlist: {
    label: "Deployment IDs",
  },
  desclist: {
    title: "Deployment details",
    terms: "Status | Environment | Branch | Commit | Region | Build time",
    details: "Ready | Production | main | 4f2a91c | iad1 | 42 seconds",
  },
  propgrid: {
    title: "Project settings",
    groups: "Build | Runtime",
    properties: "Framework | Build command | Output directory | Node.js version | Region | Memory",
    search_placeholder: "Filter settings…",
    reset_a11y: "Restore default",
    clear_a11y: "Clear filter",
  },
  treeview: {
    label: "Project files",
  },
  timeline: {
    label: "Deployment timeline",
    events: "Queued | Building | Running checks | Assigning domains | Ready",
    details: "Build received from main and waiting for an available worker. | Installing dependencies and compiling the production bundle. | Running type checks and end-to-end smoke tests against the build. | Updating edge routing and verifying TLS certificates for custom domains. | Production traffic is now served from this deployment.",
    now: "In progress",
  },
  feed: {
    label: "Team activity",
    posts: "Promoted the latest main build to production after smoke tests passed. | Added docs.acme.dev and verified the DNS records. | Raised the monthly spend limit to $500 ahead of the launch. | Rolled back the checkout API release while we investigate higher latency.",
    times: "2 minutes ago | 14 minutes ago | 1 hour ago | 3 hours ago",
    load_more: "Load more",
    new_items: "Show {n} new updates",
  },
  kanban: {
    label: "Release board",
    columns: "Backlog | In progress | Done",
    cards: "Add rate limiting to the webhook endpoint | Document custom domain verification steps | Audit unused environment variables | Migrate session storage to the edge | Reduce cold-start time on checkout routes | Upgrade build workers to Node.js 22 | Enable automatic preview comments on PRs",
    add_card: "Add task",
    move_a11y: "Move {card} to {column}",
    empty_column: "No tasks",
  },
  cardgrid: {
    label: "Templates",
    titles: "Blog | Storefront | AI chat | Documentation | Admin dashboard | Portfolio",
    meta: "MDX posts, RSS feed, and static tag archives. | Product catalog, cart state, and checkout API routes. | Streaming responses, prompt history, and rate limits. | Full-text search, sidebar navigation, and code blocks. | Role-based access, audit logs, and usage tables. | Project showcase, image optimization, and contact form.",
  },
  masonry: {
    label: "Changelog",
    captions: "Faster incremental builds. | Preview deployments now include a live status badge on every pull request. | Added regional log filtering by HTTP status. | Spend limits now send automatic email warnings at 50%, 75%, and 90% of your monthly cap so teams can adjust quotas before any project is paused. | Support for Node.js 22 runtime. | Instant rollbacks now restore both the previous build output and its matching environment variable snapshot in one step. | Custom domain verification now checks apex and wildcard records. | Team audit logs now record domain transfers, role changes, and environment secret edits with actor timestamps, and can be exported as CSV or streamed directly to external log drains.",
  },
  stat: {
    labels: "Revenue | Visitors | Error rate",
    up_a11y: "Up {delta}",
    down_a11y: "Down {delta}",
    period: "Compared with last month",
  },
  kpi: {
    label: "Usage this month",
    items: "Requests | Bandwidth | Error rate | P95 latency | Build minutes",
  },
  compare: {
    label: "Compare plans",
    products: "Hobby | Pro | Enterprise",
    features: "Team members | Bandwidth | Concurrent builds | Log retention | Preview deployments | Password protection | Single sign-on",
    values: "1 / 10 / Unlimited | 100 GB / 1 TB / Custom | 1 / 12 / Custom | 1 day / 30 days / 1 year | Included / Included / Included | Not included / Included / Included | Not included / Not included / Included",
    recommended: "Recommended",
    included: "Included",
    excluded: "Not included",
  },
  diff: {
    label: "Changes to config.json",
    added: "{n} added",
    removed: "{n} removed",
    split: "Split",
    unified: "Unified",
  },
  json: {
    expand_a11y: "Expand",
    collapse_a11y: "Collapse",
    copy: "Copy JSON",
    copied: "Copied",
  },
  log: {
    label: "Runtime logs",
    lines: "14:02:05 INFO: GET /api/projects 200 in 42 ms | 14:02:06 DEBUG: Cache hit for /api/projects | 14:02:07 INFO: POST /api/deployments 201 in 118 ms | 14:02:09 WARN: Function checkout used 91% of its memory | 14:02:11 INFO: GET /docs/domains 200 in 12 ms | 14:02:12 ERROR: Function checkout timed out after 60 s | 14:02:12 INFO: Retrying checkout, attempt 2 of 3 | 14:02:14 INFO: POST /api/checkout 200 in 1,204 ms | 14:02:15 DEBUG: Flushed 48 events to the log drain | 14:02:18 WARN: 3 requests were rate limited from 203.0.113.7 | 14:02:21 INFO: GET /api/usage 200 in 36 ms | 14:02:24 ERROR: GET /api/billing 502 in 5,003 ms",
    filter_placeholder: "Search logs…",
    levels: "All | Info | Warn | Error",
    follow: "Live",
    paused: "Paused",
    clear_a11y: "Clear search",
  },
  gantt: {
    label: "Release plan",
    tasks: "API changes | Dashboard | Load testing | Documentation | Beta | Launch",
    today: "Today",
    day: "Day {n}",
    bar_a11y: "{task}, day {start} to day {end}",
  },
};
