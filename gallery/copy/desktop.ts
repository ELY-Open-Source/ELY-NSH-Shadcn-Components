// Writer's copy, verbatim.
import { shared } from "./shared";

export const copy = {
  ...shared,
  window: {
    edited: "Edited",
    search_a11y: "Search files",
  },
  wincontrols: {
    minimize_a11y: "Minimize window",
    maximize_a11y: "Maximize window",
    restore_a11y: "Restore window",
    close_a11y: "Close window",
  },
  statusbar: {
    label: "Editor status",
    items: "Branch | Position | Encoding | Problems",
    message: "Deployed to production",
  },
  splitpane: {
    handle_a11y: "Resize panes",
    panes: "Files | Preview",
    bodies: "Browse project source files, configs, and route handlers. | Live preview of the current branch updated on every save.",
  },
  dock: {
    label: "Workspace panels",
    panels: "Files | Search | Preview | Terminal | Problems",
    bodies: "Project files and folders for the active workspace. | Find symbols, routes, and text across the repository. | Live preview of your local build with instant reload. | Run build commands, migrations, and local dev scripts. | Type errors, lint warnings, and build diagnostics.",
    close_a11y: "Close {panel}",
    drop: "Drop here",
  },
  documents: {
    label: "Open files",
    bodies: "Defines build commands, output directory, and custom route redirects for the project. | Creates the database tables for teams, projects, and deployment history. | Handles payment intents, webhook verification, and billing receipts. | Explains how to install dependencies, set environment variables, and run the project locally.",
    close_a11y: "Close {name}",
    new_a11y: "New tab",
    edited_a11y: "{name}, unsaved changes",
    empty: "No open files.",
  },
  inspector: {
    label: "Function settings",
    sections: "General | Limits | Network",
    fields: "Name | Runtime | Region | Entry point | Memory | Timeout | Port | Access",
    empty: "Select a function to see its settings.",
    access: "Private",
  },
  tray: {
    title: "2 builds running",
    items: "Open console | Pause deployments | View logs | Settings | Quit",
    trigger_a11y: "Open status menu",
  },
  shortcuts: {
    title: "Keyboard shortcuts",
    search_placeholder: "Search shortcuts…",
    groups: "General | Deployments | View",
    actions: "Open command menu | Search projects | Open settings | New deployment | Redeploy | Roll back | Toggle sidebar | Toggle logs | Switch theme",
    empty: "No shortcuts match “{query}”.",
    close_a11y: "Close shortcuts",
    open: "View shortcuts",
    clear_a11y: "Clear search",
  },
  prefs: {
    title: "Settings",
    categories: "General | Appearance | Notifications | Privacy",
    rows: "Default region | Build output | Theme | Reduce motion | Deployment alerts | Weekly summary | Share diagnostics | Crash reports",
    hints: "Choose the primary region used for new projects and functions. | Set how much detail appears in live build logs. | Match the system appearance or lock light or dark mode. | Minimize interface animations and transitions across the app. | Send a notification when production builds succeed or fail. | Email a weekly digest of usage, errors, and spend. | Send anonymous performance metrics to help improve the app. | Upload diagnostic logs automatically if the desktop app crashes.",
    reset: "Restore defaults",
    close_a11y: "Close settings",
    region_choices: "Auto | US | Europe",
    output_choices: "Quiet | Normal | Verbose",
    theme_choices: "System | Light | Dark",
  },
};
