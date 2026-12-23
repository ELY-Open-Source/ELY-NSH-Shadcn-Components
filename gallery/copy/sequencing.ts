// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  stepseq: {
    label: "Step sequencer",
    tracks: "Kick | Snare | Hi-hat | Clap",
    step_a11y: "{track}, step {step}",
    accent: "Accent",
  },
  pianoroll: {
    label: "Lead melody",
    note_a11y: "{note} at beat {beat}",
    snap: "Snap 1/16",
    empty: "Tap the grid to add a note.",
  },
  keyboard: {
    label: "Synth keyboard",
    octave: "Octave {n}",
    down_a11y: "Octave down",
    up_a11y: "Octave up",
    sustain: "Sustain",
  },
  patterngrid: {
    label: "Pattern bank",
    queued: "Queued",
    playing: "Playing",
    patterns: "A01 | A02 | A03 | A04 | B01 | B02 | B03 | B04",
  },
  arp: {
    label: "Arpeggiator",
    modes: "Up | Down | Up-down | Random",
    octaves: "Octaves",
    gate: "Gate",
    latch: "Latch",
    mode: "Mode",
    rate: "Rate",
    rates: "1/4 | 1/8 | 1/16 | 1/32",
  },
  tempotap: {
    label: "Tempo tap pad",
    tap: "Tap",
    readout: "{value} BPM",
    hint: "Tap in time to set tempo.",
    reset_a11y: "Reset tempo",
  },
  metronome: {
    label: "Metronome",
    start: "Start",
    stop: "Stop",
    readout: "{value} BPM",
    beat_a11y: "Beat {beat} of {total}",
    meters: "4/4 | 3/4 | 6/8 | 5/4",
  },
  swing: {
    label: "Groove swing",
    readout: "{value}%",
    straight: "Straight",
    grid: "Grid",
    grids: "1/8 | 1/16",
  },
  chordpad: {
    label: "Chord pads",
    key: "Key {key}",
    strum: "Strum",
    chords: "C | Dm | Em | F | G | Am | Bdim | Cmaj7",
  },
  cliplauncher: {
    label: "Clip launcher",
    tracks: "Drums | Bass | Synth | Vocals",
    scenes: "Scene {n}",
    clips: "Beat A | Fill 1 | Sub line | Octave | Pad | Arp | Hook | Ad-lib",
    empty: "Empty",
    stop_a11y: "Stop {track}",
  },
  loopbrace: {
    label: "Loop region",
    start: "Start",
    end: "End",
    readout: "Bar {start}–{end}",
    length: "Bars: {n}",
  },
  arranger: {
    label: "Song arrangement",
    sections: "Intro | Verse | Chorus | Bridge | Outro",
    tracks: "Drums | Bass | Synth | Vocals",
    readout: "Bars: {bars}",
    block_a11y: "{section} on {track}, bar {bar}",
  },
  looks: {
    default: "Default",
    plain: "Frameless",
    primary: "Primary fill",
    secondary: "Subtle fill",
    outline: "Outlined",
    named: "Labeled keys",
    playing: "Playing",
    empty: "Empty",
  },
};
