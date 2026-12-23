// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  device: {
    label: "Synthesizer front panel",
    model: "Vektor Poly 8",
    serial: "Serial {n}",
    power_a11y: "Toggle power",
    standby: "Standby",
  },
  rack: {
    label: "Modular rack",
    modules: "VCO | Filter | Amplifier | Envelope | LFO | Mixer",
    hp: "{n} HP",
    free: "{n} HP free",
    module_a11y: "{name}, {hp} HP module",
  },
  cable: {
    label: "Modular patch cable",
    jacks: "Out A | Out B | CV in | FM in",
    plug_a11y: "Patch from {from} to {to}",
  },
  patchbay: {
    label: "Signal routing patch bay",
    outputs: "Osc 1 | Osc 2 | LFO | Envelope | Clock | Noise",
    inputs: "Pitch | Cutoff | Resonance | Level | Gate | Sync",
    out_row: "Outputs",
    in_row: "Inputs",
    hint: "Tap an output, then an input to patch.",
    link_a11y: "Patched {from} to {to}",
    clear_a11y: "Clear all patches",
  },
  gridlabel: {
    label: "Channel scribble strip",
    names: "Kick | Snare | Hat | Bass | Lead | Pad | FX 1 | Main",
    bank: "Bank {n}",
    prev_a11y: "Previous bank",
    next_a11y: "Next bank",
  },
  silk: {
    legends: "Voice | Filter | Amplifier | Mod | Master",
  },
  pageleds: {
    label: "Page indicator LEDs",
    page_a11y: "Page {n} of {total}",
    prev_a11y: "Previous page",
    next_a11y: "Next page",
  },
  modesel: {
    label: "Operating mode selector",
    modes: "Synth | Drums | Tape | Mixer | Sync",
    key: "Mode",
    mode_a11y: "Mode: {mode}",
  },
};
