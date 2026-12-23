// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  crumbs: {
    items: "ELY-01 | RACK A1 | UNIT 04 | CHANNEL 01 | EQUALIZER",
    label: "Breadcrumb navigation",
    expand: "Show hidden path levels",
  },
  pages: {
    label: "Take log pagination",
    prev_a11y: "Previous page",
    next_a11y: "Next page",
    page_a11y: "Page {n}",
    ellipsis_a11y: "More pages",
    caption: "Showing page {n} of {total} recorded take sheets.",
  },
  tabs: {
    items: "PREAMP | EQ | DYNAMICS | ROUTING",
    bodies: "Discrete Class-A input stage with +60 dB gain range and -20 dB pad. | Four-band parametric equalizer with sweepable high-pass filter. | Optical compressor and peak limiter with selectable sidechain source. | Assign channel output to main stereo bus, cue mixes, or aux sends.",
    label: "Channel strip sections",
  },
  nav: {
    items: "CONSOLE | PATCHBAY | METERS | PRESETS | DIAGNOSTICS",
    badge: "{n} active alerts",
    label: "Primary console navigation",
  },
  menu: {
    items: "SAVE PRESET | DUPLICATE SLOT | EXPORT BANK | LOCK SLOT | COMPARE A/B | ERASE PRESET",
    shortcuts: "⌘S | ⇧⌘D | ⌘E",
    description: "Write all eight channel strips to onboard flash slot 04.",
  },
  anchors: {
    heading: "ON THIS SHEET",
    items: "SPECIFICATIONS | PINOUT | CALIBRATION | THERMAL",
    bodies: "Dynamic range 124 dB A-weighted across balanced XLR outputs at 48 kHz. | Rear DB-25 and XLR connectors follow AES59 balanced wiring standards. | Run zero-offset trim every 90 days using the internal reference oscillator. | Passive aluminum heatsink rated for continuous 45 C rack operation.",
    jump: "Jump to {name}",
  },
  back: {
    label: "BACK",
    a11y: "Return to previous screen",
    parent: "RACK A1",
    current: "UNIT 04 // PREAMP",
  },
  steps: {
    items: "WARMUP | ZERO OFFSET | GAIN TRIM | VERIFY",
    complete: "Complete",
    current: "Current",
    upcoming: "Upcoming",
    a11y: "Step {n} of {total}: {name}, {state}",
    next: "NEXT",
    back: "BACK",
  },
  dots: {
    items: "MOD 01 // PREAMP | MOD 02 // FILTER | MOD 03 // CLOCK | MOD 04 // METER",
    item_a11y: "Module {n} of {total}",
    label: "Rack module slides",
  },
  skip: {
    label: "SKIP TO MAIN PANEL",
    heading: "SIGNAL MATRIX",
    body: "Active routing table for all eight balanced input channels.",
    hint: "Press Tab to reveal the skip link above the console bar.",
  },
};
