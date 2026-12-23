// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  check: {
    label: "ARM MAIN OUTPUT",
    hint: "Route master bus signal to rear XLR jacks.",
    error: "Confirm output arming before starting capture.",
  },
  checks: {
    label: "TELEMETRY CHANNELS",
    items: "BUS VOLTAGE | RAIL CURRENT | DAC TEMP | CLOCK JITTER | PEAK CLIP | FAN RPM",
    hints: "Monitor +48V phantom rail stability. | Track analog stage draw in milliamps. | Log converter die temperature every second. | Measure word-clock drift in picoseconds. | Flag samples exceeding -0.1 dBFS. | Record chassis cooling fan speed.",
    count: "{n} OF {total} ACTIVE",
  },
  switch: {
    label: "PHANTOM POWER",
    hint: "Supply +48V DC to condenser mic inputs.",
    on: "ON",
    off: "OFF",
  },
  tri: {
    label: "ALL INPUT CHANNELS",
    items: "CH 01 MIC | CH 02 MIC | CH 03 LINE | CH 04 LINE",
    mixed: "PARTIAL",
  },
  checkcard: {
    label: "DSP MODULES",
    titles: "HIGH-PASS FILTER | SOFT LIMITER | DITHER ENGINE",
    bodies: "Roll off sub-sonic rumble below 80 Hz on all mic inputs. | Catch transient peaks smoothly before A/D conversion. | Apply shaped noise floor for 16-bit export paths.",
    meta: "80 HZ / 18 DB | -0.3 DBFS | TPDF / 16-BIT",
  },
  toggle_chip: {
    items: "SOLO | MUTE | PHASE | PAD | MONO",
  },
  rocker: {
    label: "MAINS RELAY",
    on: "I",
    off: "O",
    value: "RELAY: {state}",
  },
  power: {
    label: "UNIT POWER",
    on: "ONLINE",
    off: "STANDBY",
    value: "POWER: {state}",
  },
};
