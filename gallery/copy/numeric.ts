// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  number: {
    label: "Concurrent builds",
    hint: "Maximum number of builds that can run at once.",
  },
  stepper: {
    label: "Team seats",
  },
  slider: {
    label: "Log sampling rate",
    value: "{value}%",
  },
  range: {
    label: "Function memory",
    low: "Minimum memory",
    high: "Maximum memory",
    value: "{value} MB",
  },
  vslider: {
    value: "{value}%",
    items: "CPU | Memory | Disk",
  },
  rating: {
    label: "Template rating",
    star: "{n} of {total} stars",
    value: "{n} of {total}",
  },
  currency: {
    label: "Monthly spend limit",
    hint: "New deployments pause when monthly usage reaches this cap.",
  },
  percent: {
    label: "Canary traffic share",
    hint: "Share of production requests routed to the new release.",
  },
  unit: {
    label: "Function timeout",
  },
  scrub: {
    label: "Cache duration",
    hint: "Drag sideways or use the arrow keys to adjust.",
    value: "{value} s",
  },
  size: {
    small: "Small",
    default: "Default",
    large: "Large",
  },
  steps: {
    label: "Minimum instances",
  },
  priority: {
    label: "Incident priority",
    step: "Priority {n} of {total}",
  },
};
