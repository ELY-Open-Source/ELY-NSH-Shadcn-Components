// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  button: {
    small: "Small",
    default: "Default",
    large: "Large",
    deploy: "Deploy",
    delete: "Delete project",
    logs: "View logs",
    invite: "Invite teammate",
    cancel: "Cancel",
    docs: "View docs",
    icons: "With icons",
    newProject: "Create project",
    addDomain: "Add domain",
    redeploy: "Redeploy",
    remove: "Remove",
  },
  close: {
    label: "Close panel",
  },
  iconButton: {
    add: "Create project",
    settings: "Open project settings",
    search: "Search deployments",
    notifications: "Open notifications",
    more: "Open more actions",
  },
  group: {
    label: "Deployment actions",
    redeploy: "Redeploy",
    promote: "Promote",
    rollback: "Roll back",
  },
  split: {
    more: "More deploy options",
    deploy: "Deploy",
    items: "Deploy without cache | Deploy to staging | Schedule deployment",
  },
  fab: {
    create: "Start new deployment",
  },
  keycap: {
    esc: "Esc",
    shift: "Shift",
    enter: "Enter",
    space: "Space",
    command: "Command",
    option: "Option",
  },
  toggle: {
    star: "Star",
    watch: "Watch",
    pin: "Pin",
    live: "Stream live",
  },
  copy: {
    id: "Deployment ID",
    url: "Production URL",
    copyId: "Copy deployment ID",
    copyUrl: "Copy production URL",
  },
  hold: {
    promote: "Hold to promote",
    delete: "Hold to delete",
  },
  loading: {
    deploy: "Deploy",
    deploying: "Deploying…",
    save: "Save settings",
    saving: "Saving…",
  },
};
