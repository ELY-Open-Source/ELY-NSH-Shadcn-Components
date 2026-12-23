// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  scope: { label: "OSCILLOSCOPE", sine: "SINE", square: "SQUARE", saw: "SAW", run: "RUN", hold: "HOLD", rate: "RATE: {rate} HZ" },
  waveform: {
    label: "Audio clip waveform",
    position_a11y: "Playhead at {time}",
    region: "SEL {start}–{end}",
    zoom_in_a11y: "Zoom waveform in",
    zoom_out_a11y: "Zoom waveform out",
  },
  spectrum: {
    label: "FFT spectrum analyzer",
    bands: "60 | 250 | 1K | 4K | 16K",
    unit: "HZ",
    modes: "BARS | LINE",
    freeze: "FREEZE",
    readout: "{freq} HZ // {db} DB",
  },
  envelope: {
    label: "ADSR envelope editor",
    stages: "A | D | S | R",
    readout: "{stage}: {value}",
    point_a11y: "{stage} breakpoint",
  },
  lfo: {
    label: "LFO modulation waveform",
    shapes: "SINE | TRI | SAW | SQUARE | S&H",
    rate: "RATE",
    depth: "DEPTH",
    sync: "SYNC",
    readout: "{value} HZ",
  },
  filtercurve: {
    label: "Filter response curve",
    types: "LP | HP | BP | NTCH",
    cutoff: "CUTOFF",
    reso: "RESO",
    readout: "{freq} HZ // Q {q}",
  },
  eq: {
    label: "Four-band EQ curve",
    bands: "LOW | LO-MID | HI-MID | HIGH",
    readout: "{band} {freq} HZ {gain} DB",
    bypass: "BYPASS",
    node_a11y: "{band} EQ band",
  },
  gonio: {
    label: "Stereo phase goniometer",
    left: "L",
    right: "R",
    correlation: "CORR",
    readout: "PHASE {value}",
    mono: "PHASE WARN",
  },
  slicer: {
    label: "Audio sample slicer",
    slice_a11y: "Audition slice {n}",
    marker_a11y: "Move slice {n} marker",
    modes: "GRID | TRANS",
    count: "{n} SLICES",
  },
  reel: {
    label: "Reel-to-reel tape deck",
    play_a11y: "Play tape",
    stop_a11y: "Stop tape",
    rewind_a11y: "Rewind tape",
    forward_a11y: "Fast forward",
    speed: "7.5IPS | 15IPS",
    readout: "TC {time}",
  },
};
