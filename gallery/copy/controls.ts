// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  fader: {
    readout: "{value} dB",
    channels: "Kick | Snare | Hats | Bass | Keys | Vocals",
  },
  encoder: {
    label: "Parameter dial",
    readout: "VALUE: {value}",
    params: "Cutoff | Resonance | Drive | Attack | Decay | Mix",
  },
  steppedknob: {
    label: "Waveform",
    positions: "Sine | Triangle | Saw | Pulse | Noise",
  },
  dualknob: {
    outer: "Coarse frequency",
    inner: "Fine tune",
    readout: "Outer {outer} · Inner {inner}",
  },
  crossfader: {
    label: "Bus crossfader",
    left: "Deck A",
    right: "Deck B",
    curves: "Smooth | Sharp",
    center_a11y: "Center detent",
  },
  faderbank: {
    label: "Channel fader bank",
    channels: "Kick | Snare | Hats | Bass | Keys | Lead | Vocals | FX",
    master: "Main",
    readout: "{value} dB",
  },
  jogwheel: {
    label: "Transport jog wheel",
    modes: "Jog | Scrub",
    readout: "Frame {value}",
  },
  touchstrip: {
    label: "Modulation ribbon",
    modes: "Pitch bend | Modulation",
    hold: "Hold",
    readout: "{value}%",
  },
  xypad: {
    label: "Filter matrix",
    x_axis: "Cutoff",
    y_axis: "Resonance",
    readout: "X {x} · Y {y}",
    hold: "Hold",
  },
  lever: {
    labels: "Phantom | Filter slope | Monitor",
    positions: "On / Off | 12 dB / 24 dB / 48 dB | Main / Cue / Mute",
  },
  pushencoder: {
    label: "Preset selector",
    options: "Init | Drum bus | Warm tape | Acid bass | Studio flat | Master",
    push: "Press to load",
    readout: "Active: {value}",
  },
  drumpad: {
    pads: "Kick | Snare | Clap | Hat",
    velocity: "Velocity {value}",
  },
  padgrid: {
    label: "Performance pad grid",
    pads: "Kick | Snare | Rim | Clap | Closed hat | Open hat | Low tom | High tom | Bass 1 | Bass 2 | Chord 1 | Chord 2 | Stab | FX 1 | FX 2 | Click",
    banks: "Bank A | Bank B",
    pad_a11y: "{name}, {bank}",
  },
  transport: {
    play: "Play",
    pause: "Pause",
    stop: "Stop",
    record: "Record",
    rewind: "Rewind",
    forward: "Forward",
    loop: "Loop",
    armed_a11y: "Record armed",
  },
  shiftkey: {
    key: "Shift",
    latched: "Latched",
    hint: "Hold Shift for secondary controls, or double-press to latch.",
    secondary: "Fine step | Save slot | Clear bus | Clock sync",
  },
  size: {
    small: "Small",
    default: "Default",
    large: "Large",
  },
  knobs: {
    drive: "Drive",
    octave: "Octave",
  },
};
