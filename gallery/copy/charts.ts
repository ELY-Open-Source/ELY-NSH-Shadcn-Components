// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  linechart: {
    label: "SIGNAL LEVEL",
    area_label: "BUS HEADROOM",
    series: "CH 01 PREAMP | CH 02 LINE",
    unit: "DBFS",
  },
  barchart: {
    label: "RACK POWER DRAW",
    stacked_label: "RAIL LOAD BY SLOT",
    histogram_label: "JITTER DISTRIBUTION",
    series: "+5V LOGIC | +12V ANALOG | +48V PHANTOM",
    categories: "SLOT 1 | SLOT 2 | SLOT 3 | SLOT 4 | SLOT 5 | SLOT 6",
    unit: "MA",
    bins_unit: "PS",
  },
  piechart: {
    label: "DSP LOAD SHARE",
    donut_label: "MEMORY ALLOCATION",
    slices: "PREAMP | EQ | LIMITER | REVERB | IDLE",
    total: "TOTAL",
  },
  scatterchart: {
    label: "GAIN VS NOISE FLOOR",
    bubble_label: "MODULE THERMAL MAP",
    series: "CLASS-A STAGE | LINE STAGE",
    x_unit: "DB",
    y_unit: "DBU",
  },
  heatmap: {
    label: "CHASSIS THERMAL GRID",
    low: "25 C",
    high: "55 C",
  },
  radarchart: {
    label: "PREAMP BENCHMARK",
    axes: "GAIN | NOISE | THD | SLEW | CMRR | HEADROOM",
    series: "UNIT-01 | UNIT-04",
  },
  sparkline: {
    label: "CLOCK JITTER",
  },
  boxplot: {
    label: "CHANNEL OFFSET SPREAD",
    groups: "CH 01 | CH 02 | CH 03 | CH 04 | CH 05",
    unit: "MV",
  },
  candlestick: {
    label: "RAIL VOLTAGE SWING",
    unit: "V",
    rise: "RISE",
    fall: "FALL",
  },
  treemap: {
    label: "FLASH BANK USAGE",
    items: "DRUMS | BASS | SYNTH | VOCALS | MASTER | LAB | BACKUP | FREE",
  },
  sankey: {
    label: "CONSOLE SIGNAL FLOW",
    nodes: "XLR IN | LINE IN | ADAT IN | PREAMP | DSP BUS | MAIN OUT | CUE OUT",
  },
  funnel: {
    label: "CALIBRATION PIPELINE",
    stages: "BOOT | RAIL CHECK | CLOCK LOCK | TRIM | VERIFIED",
  },
  gauge: {
    label: "BUS HEADROOM",
    unit: "DB",
    low: "0 DB",
    high: "24 DB",
  },
  legend: {
    label: "Chart series legend",
    items: "CH 01 MIC | CH 02 LINE | AUX BUS A | MAIN OUT",
    hidden_a11y: "Hidden series",
  },
  charttooltip: {
    title: "CH 01 // 09:14:22",
    rows: "PEAK | RMS | HEADROOM",
  },
};
