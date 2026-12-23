// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  select: {
    label: "OUTPUT DEVICE",
    placeholder: "Select output device...",
    items: "MAIN OUT 1-2 | MONITOR BUS A | PHONES OUT | SPDIF COAX | ADAT OPTICAL | AES/EBU LINE",
    groups: "ANALOG OUTPUTS | DIGITAL OUTPUTS",
    clear: "CLEAR SELECTION",
    value: "OUTPUT: {value}",
  },
  native: {
    label: "SAMPLE RATE",
    items: "44.1 KHZ | 48 KHZ | 88.2 KHZ | 96 KHZ | 192 KHZ",
  },
  combobox: {
    label: "SIGNAL SOURCE",
    placeholder: "Filter signal sources...",
    items: "OSC 1 SINE | OSC 2 SAW | NOISE GEN | EXT MIC IN | LINE IN 1-2 | USB STREAM | TAPE RETURN | AUX BUS",
    empty: "NO MATCHING SOURCE",
  },
  multi: {
    label: "ROUTED CHANNELS",
    placeholder: "Select channels...",
    items: "CH 01 DRUMS | CH 02 BASS | CH 03 SYNTH | CH 04 KEYS | CH 05 VOX | CH 06 FX | CH 07 SUB | CH 08 MASTER",
    count: "{n} SELECTED",
    remove: "REMOVE {item}",
    clear: "CLEAR ALL CHANNELS",
  },
  radio: {
    label: "FILTER SLOPE",
    items: "12 DB/OCT | 24 DB/OCT | 48 DB/OCT",
    hints: "Gentle rolloff for warm tone. | Classic resonant ladder response. | Steep brickwall attenuation.",
  },
  card: {
    label: "OPERATING MODE",
    titles: "LOW LATENCY | PRECISION | ECO STANDBY",
    bodies: "Direct hardware monitoring with minimal buffer size. | Full oversampling and 64-bit internal processing. | Reduced rail voltage and dimmed display for idle bench.",
    meta: "1.2 MS / 8W | 6.4 MS / 14W | IDLE / 2W",
  },
  segment: {
    label: "TIMELINE ZOOM",
    items: "1X | 2X | 4X | 8X",
    views: "WAVE | SPEC | METER",
    views_label: "DISPLAY VIEW",
  },
  chip: {
    label: "MODULE TYPE",
    items: "OSC | FILTER | ENV | LFO | MIXER | FX | CLOCK",
    count: "{n} OF {total} TYPES",
  },
  listbox: {
    label: "PRESET LIBRARY",
    groups: "FACTORY | USER BANK",
    items: "01 INIT SINE | 02 ACID BASS | 03 TAPE PAD | 04 SUB PULSE | 05 BENCH SWEEP | 06 LAB DRONE | 07 CLOCK SYNC | 08 NOISE TEST",
    value: "LOADED: {value}",
  },
  cascader: {
    label: "HARDWARE UNIT",
    placeholder: "Select hardware unit...",
    sites: "LAB NORTH | LAB SOUTH",
    racks: "RACK A1 | RACK A2 | RACK A3 | RACK B1 | RACK B2 | RACK B3",
    units: "UNIT 01 | UNIT 02 | UNIT 03",
    back: "PREVIOUS LEVEL",
    separator: " / ",
  },
  tree: {
    label: "SIGNAL BUS",
    placeholder: "Choose signal bus...",
    roots: "INPUT BUS | MIX BUS | MONITOR BUS",
    leaves: "{root} L | {root} R | {root} AUX",
  },
  transfer: {
    source: "AVAILABLE INPUTS",
    target: "ASSIGNED INPUTS",
    items: "IN 01 MIC | IN 02 MIC | IN 03 LINE | IN 04 LINE | IN 05 INST | IN 06 INST | IN 07 AUX | IN 08 AUX",
    add: "ASSIGN SELECTED",
    remove: "REMOVE SELECTED",
    add_all: "ASSIGN ALL",
    remove_all: "REMOVE ALL",
    search: "Filter inputs...",
    count: "{n} / {total}",
    empty: "NO INPUTS",
  },
  swatch: {
    label: "TRACE COLOR",
    names: "INK | PRIMARY | ACCENT | ALERT RED | TRACE 1 | TRACE 2 | TRACE 3 | TRACE 4 | TRACE 5 | LED OFF",
    value: "SELECTED: {name}",
  },
  picker: {
    label: "BUTTON ICON",
    search: "Filter icons...",
    empty: "NO MATCHING ICON",
    value: "SELECTED: {name}",
    names: "PLUS | ARROW RIGHT | ARROW UP-RIGHT | CHEVRON DOWN | CHEVRON UP | CHECK | CLOSE | COPY | POWER | PLAY | STOP | RECORD | SHIFT | COMMAND | OPTION | ENTER | MENU | SEARCH | EYE | EYE OFF | ALERT | EDIT",
  },
};
