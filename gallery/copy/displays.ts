// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  segdisplay: {
    units: "kHz | ms",
    rate: "Sample rate",
    delay: "Delay time",
  },
  dotmatrix: {
    label: "Status message display",
    messages: "Recorder ready | Clock 48 kHz | Preset slot 04",
  },
  lcd: {
    label: "Two-line character display",
    lines: "04 Drum bus / 48 kHz sync | Ch 01 preamp / Gain +24.0 dB | Rail +48V ok / Temp 38.4 C",
    backlight_a11y: "Display backlight",
  },
  vumeter: {
    label: "Stereo VU meter",
    channels: "L | R",
    readout: "{value} VU",
  },
  peakmeter: {
    label: "Peak level meter",
    hold: "Peak hold",
    clip: "Clip",
    reset_a11y: "Reset peak hold",
    readout: "{value} dBFS",
  },
  ledbar: {
    label: "Input level",
    readout: "{value}%",
  },
  ledring: {
    label: "Encoder LED ring",
    modes: "Single | Fill | Spread",
    readout: "{value}%",
    names: "Pan | Volume | Width",
  },
  analoggauge: {
    label: "Supply voltage",
    unit: "V DC",
    low: "0 V",
    high: "50 V",
  },
  tapecounter: {
    label: "Tape position",
    reset: "Reset",
    readout_a11y: "Count {value}",
  },
  bpm: {
    label: "Master tempo",
    tap: "Tap",
    unit: "BPM",
    sync: "Sync",
  },
  battery: {
    label: "Battery level",
    charging: "Charging",
    low: "Low battery",
    readout: "{value}%",
  },
  signalbars: {
    label: "Wireless signal",
    none: "No signal",
    readout_a11y: "{bars} of {total} bars",
  },
  clockdisplay: {
    label: "Studio clock",
    modes: "24-hour | 12-hour",
    am: "AM",
    pm: "PM",
    sync: "NTP sync",
  },
  paramreadout: {
    label: "Active parameter",
    names: "Cutoff | Resonance | Drive | Attack | Release | Mix",
    readout: "{name}: {value}%",
    edited: "Edited",
  },
  size: {
    small: "Small",
    default: "Default",
    large: "Large",
  },
};
