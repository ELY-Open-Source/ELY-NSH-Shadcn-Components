// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  fader: { channel: "CH {n}", readout: "{value} DB" },
  encoder: {
    label: "PARAMETER DIAL",
    readout: "VALUE: {value}",
    params: "CUTOFF | RESO | DRIVE | ATTACK | DECAY | MIX",
  },
  steppedknob: {
    label: "WAVEFORM",
    positions: "SINE | TRI | SAW | PULSE | NOISE",
  },
  dualknob: {
    outer: "COARSE FREQ",
    inner: "FINE TUNE",
    readout: "OUTER {outer} // INNER {inner}",
  },
  crossfader: {
    label: "BUS CROSSFADER",
    left: "DECK A",
    right: "DECK B",
    curves: "SMOOTH | SHARP CUT",
    center_a11y: "Center detent",
  },
  faderbank: {
    label: "CHANNEL FADER BANK",
    channels: "CH 01 | CH 02 | CH 03 | CH 04 | CH 05 | CH 06 | CH 07 | CH 08",
    master: "MAIN",
    readout: "{value} DB",
  },
  jogwheel: {
    label: "TRANSPORT JOG",
    modes: "JOG | SCRUB",
    readout: "FRAME {value}",
  },
  touchstrip: {
    label: "MODULATION RIBBON",
    modes: "PITCH BEND | MOD",
    hold: "HOLD",
    readout: "{value}%",
  },
  xypad: {
    label: "FILTER MATRIX",
    x_axis: "CUTOFF",
    y_axis: "RESO",
    readout: "X {x} // Y {y}",
    hold: "HOLD",
  },
  lever: {
    labels: "PHANTOM | FILTER SLOPE | MONITOR",
    positions: "ON / OFF | 12 DB / 24 DB / 48 DB | MAIN / CUE / MUTE",
  },
  pushencoder: {
    label: "PRESET SELECT",
    options: "01 INIT | 02 DRUM BUS | 03 WARM TAPE | 04 ACID BASS | 05 LAB FLAT | 06 MASTER",
    push: "LOAD",
    readout: "ACTIVE: {value}",
  },
  drumpad: {
    pads: "KICK | SNARE | CLAP | HAT",
    velocity: "VEL {value}",
  },
  padgrid: {
    label: "4x4 performance pad grid",
    pads: "KICK | SNARE | RIM | CLAP | CH HAT | OH HAT | LOW TOM | HI TOM | BASS 1 | BASS 2 | CHORD 1 | CHORD 2 | STAB | FX 1 | FX 2 | CLICK",
    banks: "BANK A | BANK B",
    pad_a11y: "{name}, {bank}",
  },
  transport: {
    play: "PLAY",
    pause: "PAUSE",
    stop: "STOP",
    record: "REC",
    rewind: "REW",
    forward: "FFWD",
    loop: "LOOP",
    armed_a11y: "Record armed",
  },
  shiftkey: {
    key: "SHIFT",
    latched: "SHIFT LATCHED",
    hint: "Hold Shift to reveal secondary hardware functions.",
    secondary: "FINE STEP | SAVE SLOT | CLEAR BUS | CLOCK SYNC",
  },
};
