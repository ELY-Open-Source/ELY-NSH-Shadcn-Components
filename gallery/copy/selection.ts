// Writer's copy, verbatim.
import { shared } from "./shared";

export const copy = {
  ...shared,
  select: {
    label: "Function region",
    placeholder: "Select a region...",
    items: "Washington, D.C. | San Francisco | Montreal | London | Frankfurt | Paris",
    groups: "North America | Europe",
    clear: "Clear selection",
  },
  native: {
    label: "Node.js version",
  },
  combobox: {
    label: "Framework",
    placeholder: "Select a framework...",
    empty: "No frameworks found.",
    search: "Search frameworks...",
  },
  multi: {
    label: "Deployment reviewers",
    placeholder: "Add reviewers...",
    remove: "Remove {item}",
    clear: "Clear all reviewers",
    search: "Search teammates...",
    empty: "No teammates found.",
  },
  radio: {
    label: "Deployment protection",
    items: "Previews only | All deployments | None",
    hints: "Require team sign-in to view preview deployment URLs. | Require authentication across both preview and production releases. | Leave all deployments publicly accessible without signing in.",
  },
  card: {
    label: "Team plan",
    titles: "Hobby | Pro | Enterprise",
    bodies: "For personal projects and small experiments. | For teams shipping production apps together. | Dedicated security, support, and custom usage limits.",
    meta: "$0/mo | $20/mo | Custom",
  },
  segment: {
    label: "Usage range",
    items: "24h | 7d | 30d | 90d",
    views: "List | Grid | Board",
    views_label: "Project layout",
  },
  chip: {
    label: "Deployment status",
    items: "Ready | Building | Queued | Failed | Canceled",
  },
  listbox: {
    label: "Production branch",
    groups: "Active | Stale",
  },
  cascader: {
    label: "Database region",
    placeholder: "Select a location...",
    back: "Back to parent level",
    continents: "North America | Europe",
    countries: "United States | Canada | Mexico | Germany | France | Ireland",
    cities: "Virginia | Oregon | Toronto | Montreal | Mexico City | Monterrey | Frankfurt | Berlin | Paris | Marseille | Dublin | Cork",
  },
  tree: {
    label: "Root directory",
    placeholder: "Select a folder...",
  },
  transfer: {
    source: "Team members",
    target: "Project access",
    add: "Add selected members",
    remove: "Remove selected members",
    add_all: "Add all members",
    remove_all: "Remove all members",
    search: "Filter members...",
    count: "{n} of {total}",
    empty: "No members to show.",
  },
  swatch: {
    label: "Label color",
    names: "Primary | Gray | Red | Orange | Amber | Green | Teal | Blue | Violet | Rose",
  },
  picker: {
    label: "Project icon",
    search: "Search icons...",
    empty: "No icons found.",
    names: "Plus | Arrow right | Arrow up right | Chevron down | Chevron up | Check | Close | Copy | Power | Play | Stop | Record | Shift | Command | Option | Enter | Menu | Search | Eye | Eye off | Alert | Edit",
  },
  size: {
    small: "Small",
    default: "Default",
    large: "Large",
  },
  ghost: {
    label: "Switch environment",
    items: "Production | Preview | Development",
  },
};
