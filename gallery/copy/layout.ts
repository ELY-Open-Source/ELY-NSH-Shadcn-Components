// Writer's copy, verbatim.
import { shared } from "./shared";

export const copy = {
  ...shared,
  panel: {
    title: "Production deployment",
    meta: "Live",
    items: "Domain | Branch | Build time",
  },
  spacer: {
    title: "Deployments",
    action: "Deploy",
    items: "Bandwidth | Edge requests | Storage",
  },
  divider: {
    body: "Customer web app and checkout routes deployed from main.",
    links: "Overview | Logs | Settings",
    github: "Continue with GitHub",
    or: "Or",
    email: "Continue with email",
  },
  scroll: {
    title: "Releases",
  },
  card: {
    title: "Production",
    body: "Serves the latest ready deployment from the main branch.",
    meta: "Live",
    action: "View deployment",
    preview_title: "Preview deployments",
    preview_body: "Every branch receives a unique preview address on push.",
    preview_action: "View previews",
    upgrade_title: "Upgrade to Pro",
    upgrade_body: "Unlock team collaboration, higher usage limits, and log drains.",
    upgrade_action: "Upgrade plan",
  },
  frame: {
    action: "Deploy",
  },
};
