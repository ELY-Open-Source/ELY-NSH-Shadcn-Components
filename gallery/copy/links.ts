// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  crumbs: {
    items: "Acme | Projects | acme-web | Deployments | Build logs",
    label: "Breadcrumb",
    expand: "Show hidden path levels",
    narrow: "Narrow container",
  },
  pages: {
    label: "Deployments pagination",
    prev_a11y: "Previous page",
    next_a11y: "Next page",
    page_a11y: "Page {n}",
    ellipsis_a11y: "More pages",
    caption: "{from}–{to} of {total} deployments",
  },
  tabs: {
    items: "Overview | Logs | Domains | Settings",
    bodies: "Latest production status, active branch, and recent deployment summary. | Live build and runtime output filtered by severity and time range. | Custom hostnames, certificates, and routing rules linked to this project. | Build commands, environment variables, and team access permissions.",
    label: "Project sections",
  },
  nav: {
    items: "Overview | Deploys | Domains | Team | Alerts",
    badge: "{n} open alerts",
    label: "Workspace navigation",
  },
  menu: {
    items: "Redeploy | Copy address | Promote to production | Assign domain | Delete deployment",
    description: "Route all production traffic to this release.",
    label: "Deployment actions",
  },
  anchors: {
    heading: "On this page",
    items: "Overview | Build settings | Environment variables | Rollbacks",
    bodies: "Every push to your connected repository triggers an isolated build and publishes an immutable deployment. | Configure the install command, build command, and output directory to match your framework or monorepo layout. | Store secrets and runtime keys separately for production, preview, and local development environments. | Switch production traffic back to any previous ready deployment in seconds without running a new build.",
    jump: "Jump to {name}",
  },
  back: {
    label: "Back",
    a11y: "Back to projects",
    parent: "Projects",
  },
  steps: {
    items: "Import | Configure | Deploy | Verify",
    complete: "Complete",
    current: "Current",
    upcoming: "Upcoming",
    a11y: "Step {n} of {total}: {name}, {state}",
    next: "Continue",
    back: "Back",
  },
  dots: {
    items: "Connect a repository | Preview each change | Ship to production | Monitor live traffic",
    item_a11y: "Slide {n} of {total}",
    label: "Onboarding slides",
    bodies: "Link your Git repository to import build settings automatically. | Review every pull request on a shareable preview address before merging. | Promote verified builds globally with zero-downtime routing. | Track latency, error rates, and edge usage in real time.",
  },
  skip: {
    label: "Skip to content",
    heading: "Deployments",
    body: "Recent production and preview builds for acme-web appear here.",
    hint: "Press Tab to reveal the skip link above the navigation.",
  },
  size: {
    small: "Small",
    default: "Default",
    large: "Large",
  },
};
