// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  stepseq: {
    label: "16-step drum sequencer",
    tracks: "KICK | SNARE | HAT | PERC",
    step_a11y: "{track} step {step}",
    accent: "ACCENT",
  },
  pianoroll: {
    label: "MIDI piano roll editor",
    note_a11y: "Note {note} at beat {beat}",
    snap: "1/16",
    empty: "Tap grid to add notes.",
  },
  keyboard: {
    label: "Two-octave synth keyboard",
    octave: "OCT {n}",
    down_a11y: "Octave down",
    up_a11y: "Octave up",
    sustain: "HOLD",
  },
  patterngrid: {
    label: "Pattern bank selector",
    patterns: "A01 | A02 | A03 | A04 | B01 | B02 | B03 | B04",
    queued: "QUEUED",
    playing: "PLAYING",
  },
  arp: {
    label: "Arpeggiator controls",
    modes: "UP | DOWN | UP/DOWN | RANDOM",
    rates: "1/4 | 1/8 | 1/16 | 1/32",
    octaves: "OCT",
    gate: "GATE",
    latch: "LATCH",
  },
  tempotap: {
    label: "Tap tempo pad",
    tap: "TAP",
    readout: "{value} BPM",
    hint: "Tap rhythm to set BPM",
    reset_a11y: "Reset tap tempo",
  },
  metronome: {
    label: "Studio metronome",
    start: "START",
    stop: "STOP",
    meters: "4/4 | 3/4 | 6/8 | 5/4",
    readout: "{value} BPM",
    beat_a11y: "Beat {beat} of {total}",
  },
  swing: {
    label: "Groove swing control",
    readout: "SWING {value}%",
    grids: "1/8 | 1/16",
    straight: "STRAIGHT",
  },
  chordpad: {
    label: "Scale chord pads",
    chords: "C | Dm | Em | F | G | Am | Bdim | Cmaj7",
    key: "KEY {key}",
    strum: "STRUM",
  },
  cliplauncher: {
    label: "Session clip launcher",
    tracks: "DRUMS | BASS | SYNTH | VOX",
    scenes: "SCN {n}",
    clips: "BEAT A | FILL 1 | SUB A | ARP 1 | PAD A | LEAD 1 | CHOP A | HOOK 1",
    empty: "EMPTY",
    stop_a11y: "Stop {track} track",
  },
  loopbrace: {
    label: "Loop range selector",
    start: "IN",
    end: "OUT",
    readout: "BAR {start}–{end}",
    length: "{n} BARS",
  },
  arranger: {
    label: "Song section arranger",
    sections: "INTRO | VERSE | CHORUS | BRIDGE | OUTRO",
    tracks: "DRUMS | BASS | SYNTH | VOX",
    readout: "{bars} BARS",
    block_a11y: "{section} on {track}, bar {bar}",
  },
};
