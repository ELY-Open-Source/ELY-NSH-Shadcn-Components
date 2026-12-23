// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  segdisplay: {
    label: "Seven-segment readout",
    digits_demo: "48.000",
    units: "HZ | BPM | MS",
  },
  dotmatrix: {
    label: "Dot matrix display",
    messages: "ELY 01 ONLINE | CLOCK 48 KHZ | PRESET SLOT 04",
  },
  lcd: {
    label: "Hardware LCD window",
    lines: "04 DRUM BUS / 48KHZ ADAT SYNC | CH 01 PREAMP / GAIN +24.0 DB | RAIL +48V OK / TEMP 38.4 C",
    backlight_a11y: "Toggle LCD backlight",
  },
  vumeter: {
    label: "Stereo VU meter",
    channels: "L | R",
    readout: "{value} VU",
  },
  peakmeter: {
    label: "Peak level meter",
    hold: "PEAK HOLD",
    clip: "CLIP",
    reset_a11y: "Reset peak hold",
    readout: "{value} DBFS",
  },
  ledbar: {
    label: "Segmented LED bar",
    readout: "{value}%",
  },
  ledring: {
    label: "Encoder LED ring",
    modes: "SINGLE | FILL | SPREAD",
    readout: "{value}%",
  },
  analoggauge: {
    label: "Analog rail gauge",
    unit: "V DC",
    low: "0 V",
    high: "50 V",
  },
  tapecounter: {
    label: "Tape position counter",
    reset: "RESET",
    readout_a11y: "Tape counter {value}",
  },
  bpm: {
    label: "Master tempo display",
    tap: "TAP",
    unit: "BPM",
    sync: "SYNC",
  },
  battery: {
    label: "Backup battery gauge",
    charging: "CHARGING",
    low: "LOW BATT",
    readout: "{value}%",
  },
  signalbars: {
    label: "Sync signal strength",
    none: "NO LOCK",
    readout_a11y: "{bars} of {total} signal bars",
  },
  clockdisplay: {
    label: "Studio wall clock",
    modes: "24H | 12H",
    am: "AM",
    pm: "PM",
    sync: "NTP SYNC",
  },
  paramreadout: {
    label: "Active parameter readout",
    names: "CUTOFF | RESO | DRIVE | ATTACK | RELEASE | MIX",
    readout: "{name}: {value}",
    edited: "EDITED",
  },
};
