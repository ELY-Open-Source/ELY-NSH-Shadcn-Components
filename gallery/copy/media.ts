// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  icon: {
    glyphs: "GLYPHS",
    colors: "COLORS",
    indicator: "INDICATOR",
    plus: "PLUS",
    arrowRight: "ARROW RIGHT",
    arrowUpRight: "ARROW UP RIGHT",
    chevronDown: "CHEVRON DOWN",
    chevronUp: "CHEVRON UP",
    check: "CHECK",
    close: "CLOSE",
    copy: "COPY",
    power: "POWER",
    play: "PLAY",
    stop: "STOP",
    record: "RECORD",
    shift: "SHIFT",
    command: "COMMAND",
    option: "OPTION",
    enter: "ENTER",
    menu: "MENU",
  },
  image: {
    alt: "ELY-01 front panel orthographic view showing eight channel strips and OLED meter bridge.",
    caption: "ELY-01 console chassis, rev. 4 anodized aluminum.",
    broken_alt: "Rear XLR patchbay wiring diagram.",
    fallback: "NO SIGNAL",
  },
  avatar: { names: "MIRA TANAKA | JONAS LIND | DEVON CHEN", label: "{name}" },
  avatars: { label: "CONSOLE OPERATORS", overflow: "+{n}", more: "{n} MORE OPERATORS" },
  logo: { mark: "ELY-01", tagline: "ORTHOGRAPHIC INSTRUMENT", label: "ELY-01 CONSOLE" },
  ratio: { wide: "16:9 // SCOPE FEED", square: "1:1 // MODULE COVER" },
  thumb: {
    items: "TAKE 01 DRUMS | TAKE 02 BASS | TAKE 03 SYNTH | TAKE 04 MASTER",
    duration: "{m}:{s}",
    selected: "SELECTED: {label}",
  },
  qr: {
    payload: "https://example.com/ely-01/sn/0491-x8",
    caption: "Scan to pair ELY-01 companion telemetry.",
    label: "PAIRING QR CODE",
  },
  barcode: { value: "ELY01-2026-0491X8", label: "SERIAL BARCODE ELY01-2026-0491X8" },
  video: {
    title: "BENCH CAM 01 // SCOPE",
    timecode: "TC {t}",
    live: "LIVE",
    paused: "PAUSED",
    play: "PLAY FEED",
    pause: "PAUSE FEED",
  },
};
