// Writer's copy, verbatim.
export const shared = {
  sections: {
    variants: "Variants",
    sizes: "Sizes",
    states: "States",
  },
  knob: {
    gain: "Gain",
    cutoff: "Cutoff",
    reso: "Resonance",
    readout: "{label}: {value}",
  },
  dialog: {
    open: "Delete project",
    title: "Delete project",
    body: "This permanently deletes {id} and cannot be undone.",
    confirm: "Delete",
    cancel: "Cancel",
    last: "Last action: {action}",
    deleted: "Deleted",
    kept: "Kept",
  },
};

/** `text` with each `{key}` replaced. */
export function fill(text: string, values: Record<string, string | number>): string {
  return text.replace(/\{(\w+)\}/g, (_, key: string) => String(values[key]));
}
