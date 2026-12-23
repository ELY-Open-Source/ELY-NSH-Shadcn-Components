// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  check: {
    error: "Accept the terms of service to create a team.",
    approval: "Require production approval",
    approval_hint: "A teammate must approve each deployment before it goes live.",
    updates: "Receive product updates by email",
    terms: "Accept the terms of service",
  },
  checks: {
    label: "Email notifications",
    items: "Deployment failed | Domain changed | Usage near limit",
    hints: "Send an email when a build or deployment fails. | Notify the team when DNS or domain settings change. | Alert billing contacts before reaching plan quotas.",
  },
  switch: {
    on: "On",
    off: "Off",
    auto: "Auto-deploy main branch",
    auto_hint: "Start a production deployment on every push to main.",
    preview: "Pull request previews",
    preview_hint: "Build a unique preview URL for each pull request.",
    protect: "Password-protect previews",
    protect_hint: "Require a password before opening preview deployments.",
  },
  tri: {
    label: "All environments",
    items: "Production | Preview | Development",
  },
  checkcard: {
    label: "Project add-ons",
    titles: "Web analytics | Speed insights | Log drains",
    bodies: "Track visitors and page views without client cookies. | Measure real-user latency and Web Vitals per route. | Forward runtime and build logs to external collectors.",
    meta: "$10/mo | $15/mo | $20/mo",
  },
  power: {
    label: "Development server",
    on: "Running",
    off: "Stopped",
  },
  size: {
    small: "Small",
    default: "Default",
    large: "Large",
  },
  chip: {
    items: "Errors | Warnings | Info | Debug | Trace",
  },
  rocker: {
    maintenance: "Maintenance mode",
    cache: "Edge cache",
  },
};
