// Writer's copy, verbatim.
import { shared } from "./shared";

export const copy = {
  ...shared,
  pull: {
    label: "Activity",
    pull: "Pull to refresh",
    release: "Release to refresh",
    loading: "Refreshing…",
    done: "Updated at {time}",
    items: "Production deployment is ready | Build failed on a preview | Domain verified | New team member joined | Usage reached 80% of the limit | Preview deployment is ready | Environment variable changed | Invoice paid | Function timed out | Certificate renewed",
  },
  swipe: {
    label: "Deployments",
    details: "Production, ready in 42 seconds | Preview, building | Preview, failed after 18 seconds | Production, ready in 38 seconds",
    leading: "Pin",
    trailing: "Export | Delete",
    removed: "{title} deleted",
    undo: "Undo",
  },
  largetitle: {
    title: "Projects",
    subtitle: "All systems operational",
    search: "Search projects",
    actions_a11y: "New project | Settings | Clear search",
  },
  infinite: {
    label: "Request log",
    loading: "Loading more…",
    end: "No more requests",
    failed: "Could not load more requests.",
    retry: "Retry",
  },
  wheel: {
    label: "Deployment schedule",
    columns: "Day | Hour | Minute",
    days: "Every day | Weekdays | Weekends | Monday | Tuesday | Wednesday | Thursday | Friday | Saturday | Sunday",
  },
  kbtool: {
    label: "Form navigation",
    prev_a11y: "Previous field",
    next_a11y: "Next field",
    done: "Done",
    fields: "Project name | Root directory | Build command",
    placeholders: "my-project | apps/web | npm run build",
  },
  sticky: {
    label: "Team members",
  },
  onboarding: {
    titles: "Connect a repository | Deploy on every push | Share a preview | Go live",
    bodies: "Import a Git repository and detect build commands and output settings automatically. | Every commit to a branch triggers an isolated build with live logs and status checks. | Send teammates a unique preview URL for each pull request before merging to main. | Promote ready builds to your custom domains globally with zero-downtime rollbacks.",
    skip: "Skip",
    next: "Continue",
    start: "Get started",
    page_a11y: "Page {n} of {total}",
  },
};
