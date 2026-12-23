// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  device: {
    label: "Hardware console faceplate",
    model: "ELY-01 REV4",
    serial: "SN {n}",
    power_a11y: "Toggle power",
    standby: "STANDBY",
  },
  rack: {
    label: "Eurorack module bay",
    modules: "VCO-1 | VCF-4P | VCA-2 | ADSR | LFO-Q | MIX-4",
    hp: "{n} HP",
    free: "{n} HP FREE",
    module_a11y: "{name}, {hp} HP module",
  },
  cable: {
    label: "Modular patch cable",
    jacks: "OUT A | OUT B | CV IN | FM IN",
    plug_a11y: "Patch from {from} to {to}",
  },
  patchbay: {
    label: "Signal routing patchbay",
    outputs: "OSC1 | OSC2 | LFO | ENV | CLK | NOISE",
    inputs: "PITCH | CUT | RESO | VCA | GATE | SYNC",
    out_row: "OUTPUTS",
    in_row: "INPUTS",
    hint: "Tap output then input to patch.",
    link_a11y: "Patched {from} to {to}",
    clear_a11y: "Clear all patches",
  },
  gridlabel: {
    label: "Channel scribble strip",
    names: "KICK | SNARE | HAT | BASS | LEAD | PAD | FX 1 | MAIN",
    bank: "BANK {n}",
    prev_a11y: "Previous bank",
    next_a11y: "Next bank",
  },
  silk: {
    legends: "OSCILLATOR | FILTER BUS | AMP STAGE | MOD MATRIX | MASTER OUT",
  },
  pageleds: {
    label: "Page indicator LEDs",
    page_a11y: "Page {n} of {total}",
    prev_a11y: "Previous page",
    next_a11y: "Next page",
  },
  modesel: {
    label: "Operating mode selector",
    modes: "SYNTH | DRUM | TAPE | MIXER | SYNC",
    key: "MODE",
    mode_a11y: "Mode: {mode}",
  },
};
