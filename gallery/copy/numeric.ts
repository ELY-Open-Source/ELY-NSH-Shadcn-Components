// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  number: {
    label: "MASTER TEMPO",
    hint: "Internal clock rate in beats per minute.",
  },
  stepper: {
    label: "ACTIVE CHANNELS",
    value: "{value} CHANNELS",
  },
  slider: {
    label: "OUTPUT LEVEL",
    value: "{value}%",
  },
  range: {
    label: "BANDPASS RANGE",
    low: "LOW CUTOFF",
    high: "HIGH CUTOFF",
    value: "{low} – {high} HZ",
  },
  vslider: {
    label: "AUX SEND",
    value: "{value} DB",
  },
  rating: {
    label: "SIGNAL QUALITY",
    star: "{n} OF {total}",
    value: "{n} / {total}",
  },
  currency: {
    label: "UNIT BUDGET",
    symbol: "$",
    hint: "Estimated hardware bill of materials.",
  },
  percent: {
    label: "DRY / WET MIX",
    hint: "Blend between dry input and wet bus.",
    symbol: "%",
  },
  unit: {
    label: "DELAY TIME",
    units: "MS | S | BPM | HZ",
  },
  scrub: {
    label: "FINE TUNE",
    hint: "Drag sideways or use arrow keys to adjust.",
    value: "{value} CENTS",
  },
};
