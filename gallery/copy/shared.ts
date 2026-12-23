// Writer's copy, verbatim.
export const shared = {
  sections: { variants: "VARIANTS", sizes: "SIZES", states: "STATES" },
  knob: { gain: "GAIN", cutoff: "CUTOFF", reso: "RESO", readout: "{label}: {value}" },
  dialog: {
    open: "DELETE RECORD",
    title: "DELETE RECORD",
    body: "Delete record {id}? This action cannot be undone.",
    confirm: "DELETE",
    cancel: "CANCEL",
    last: "LAST: {action}",
    deleted: "DELETED",
    kept: "KEPT",
  },
};

/** `text` with each `{key}` replaced. */
export function fill(text: string, values: Record<string, string | number>): string {
  return text.replace(/\{(\w+)\}/g, (_, key: string) => String(values[key]));
}
