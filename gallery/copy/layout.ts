// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  boxes: {
    items: "OSC A | FILTER 1 | ENV GEN | LFO BUS | MIX OUT | CLOCK",
    center: "Centered within the 24pt module frame.",
    container: "Content constrained to the maximum readable column width.",
  },
  spacer: { start: "ELY-01", end: "48 KHZ" },
  divider: { label: "AUXILIARY BUS", above: "MAIN INPUTS", below: "SEND RETURNS" },
  scroll: {
    label: "CONSOLE EVENT LOG",
    items: "00:00.012 POWER RAIL +48V LOCKED | 00:00.048 WORD CLOCK SYNC 48 KHZ | 00:00.104 DAC CALIBRATION PASSED | 00:00.219 CH 01 PREAMP GAIN +24 DB | 00:00.380 CH 02 PAD -20 DB ENGAGED | 00:00.512 BUS A LIMITER ARMED | 00:00.740 MIDI CLOCK IN DETECTED | 00:01.005 PRESET SLOT 04 LOADED | 00:01.420 TEMP SENSOR 38.4 C NOMINAL | 00:01.890 USB STREAM BUFFER 64 SAMPLES | 00:02.115 RECORDING ARMED ON CH 01 | 00:02.500 TELEMETRY STREAM ACTIVE",
  },
  safe: { note: "Inset clear of hardware status bars." },
  panel: {
    title: "SIGNAL MATRIX",
    meta: "8X8 // LIVE",
    body: "Routes eight analog input channels across main, cue, and aux output buses.",
  },
  frame2: { tag: "UNIT 04 // PREAMP", body: "Discrete Class-A stage with optical gain stepping." },
  module: {
    title: "CLOCK GENERATOR",
    body: "Temperature-compensated crystal oscillator driving internal and ADAT buses.",
    meta: "48 KHZ // ±1 PPM",
    action: "CALIBRATE",
  },
};
