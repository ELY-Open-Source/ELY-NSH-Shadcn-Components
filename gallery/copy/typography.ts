// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  heading: {
    index: "01",
    section: "SIGNAL ROUTING",
    title: "MIXER CONSOLE",
    display: "ELY-01",
  },
  label: {
    text: "INPUT GAIN",
    note: "DB",
    required: "REQUIRED",
  },
  caption: {
    index: "FIG. 04",
    text: "Frequency response measured across balanced XLR outputs at 48 kHz.",
  },
  code: {
    before: "Run ",
    text: "ely-ctl calibrate --all",
    after: " before starting capture.",
  },
  codeblock: {
    title: "bench.toml",
    copy: "COPY CONFIG",
    code: "[device]\nmodel = \"ELY-01\"\nsample_rate = 48000\nclock = \"internal\"\n[bus.main]\ngain_db = -3.0\nphantom_48v = true\nlimiter = \"soft\"",
  },
  kbd: {
    keys: "CMD | SHIFT | R",
    action: "RESET ALL METERS",
  },
  textlink: {
    inline: "hardware reference",
    before: "Inspect full pinout details in the ",
    after: " before wiring rear buses.",
    external: "SPEC SHEET",
  },
  blockquote: {
    text: "A clean signal path begins with honest measurement; every decibel lost in the analog stage cannot be recovered later.",
    cite: "ELY LAB MANUAL // REV 4",
  },
  truncate: {
    text: "The ELY-01 front panel pairs a discrete Class-A preamp with a 32-bit converter stage. Every rotary encoder uses optical detents rated for one million cycles without mechanical drift. Rear balanced XLR and TRS jacks share a star-ground bus to keep noise floor below -124 dBu. Firmware updates apply over USB-C without erasing stored calibration tables.",
    more: "MORE",
    less: "LESS",
  },
  highlight: {
    text: "Route the clock signal to bus A, then verify clock sync before recording.",
    query: "clock",
  },
  numdisplay: {
    label: "BUS OUTPUT",
    unit: "DBFS",
    delta_label: "PEAK DELTA",
  },
  time: {
    label: "LAST CALIBRATION",
    units: "JUST NOW | {n}S AGO | {n}M AGO | {n}H AGO | {n}D AGO",
  },
  readout: {
    label: "CARRIER FREQ",
    unit: "HZ",
    label2: "RAIL VOLTAGE",
    unit2: "V",
  },
};
