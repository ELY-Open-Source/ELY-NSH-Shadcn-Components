// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  scope: { label: "Oscilloscope", sine: "Sine", square: "Square", saw: "Saw", run: "Run", hold: "Hold", rate: "Rate: {rate} Hz" },
  waveform: {
    label: "Audio clip waveform",
    position_a11y: "Playhead at {time}",
    region: "Selection {start}–{end}",
    zoom_in_a11y: "Zoom waveform in",
    zoom_out_a11y: "Zoom waveform out",
  },
  spectrum: {
    label: "Spectrum analyzer",
    bands: "60 | 250 | 1k | 4k | 16k",
    unit: "Hz",
    modes: "Bars | Line",
    freeze: "Freeze",
    readout: "{freq} Hz · {db} dB",
  },
  envelope: {
    label: "ADSR envelope editor",
    stages: "Attack | Decay | Sustain | Release",
    readout: "{stage}: {value}",
    point_a11y: "{stage} breakpoint",
  },
  lfo: {
    label: "LFO modulation waveform",
    shapes: "Sine | Triangle | Saw | Square | Random",
    rate: "Rate",
    depth: "Depth",
    sync: "Sync",
    readout: "{value} Hz",
  },
  filtercurve: {
    label: "Filter response curve",
    types: "Low pass | High pass | Band pass | Notch",
    cutoff: "Cutoff",
    reso: "Resonance",
    readout: "{freq} Hz · Q {q}",
  },
  eq: {
    label: "Four-band EQ curve",
    bands: "Low | Low mid | High mid | High",
    readout: "{band} · {freq} Hz · {gain} dB",
    bypass: "Bypass",
    node_a11y: "{band} EQ band",
  },
  gonio: {
    label: "Stereo phase goniometer",
    left: "L",
    right: "R",
    correlation: "Correlation",
    readout: "Phase {value}",
    mono: "Phase warning",
  },
  slicer: {
    label: "Audio sample slicer",
    slice_a11y: "Audition slice {n}",
    marker_a11y: "Move slice {n} marker",
    modes: "Grid | Transient",
    count: "Slices: {n}",
  },
  reel: {
    label: "Reel-to-reel tape deck",
    play_a11y: "Play tape",
    stop_a11y: "Stop tape",
    rewind_a11y: "Rewind tape",
    forward_a11y: "Fast forward",
    speed: "7.5 ips | 15 ips",
    readout: "Time {time}",
  },
  looks: {
    default: "Default",
    plain: "Frameless",
    secondary: "Subtle fill",
  },
};
