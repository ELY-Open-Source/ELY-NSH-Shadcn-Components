// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  button: {
    outline: "LEARN MORE",
    primary: "CONFIRM ACTION",
    accent: "CREATE NEW",
    quiet: "CANCEL",
    small: "SMALL",
    default: "DEFAULT",
    large: "LARGE",
    disabled: "UNAVAILABLE",
    pressed: "PRESSED: {n}",
  },
  close: { open: "CLOSE POSITION", label: "CLOSE", closed: "CLOSED" },
  iconButton: { add: "ADD", settings: "SETTINGS", play: "PLAY", power: "POWER", pressed: "PRESSED: {n}" },
  toggle: { mute: "MUTE", solo: "SOLO", arm: "ARM", on: "ON", off: "OFF", state: "{label}: {state}" },
  group: { cut: "CUT", copy: "COPY", paste: "PASTE", last: "LAST: {action}", label: "EDIT ACTIONS" },
  split: {
    export: "EXPORT",
    runNow: "RUN NOW",
    saveToDrive: "SAVE TO DRIVE",
    exportCsv: "EXPORT AS CSV",
    deleteRecord: "DELETE RECORD",
    last: "LAST: {action}",
    more: "MORE ACTIONS",
  },
  link: { docs: "DOCS", changelog: "CHANGELOG" },
  fab: { create: "CREATE NEW" },
  copy: { value: "ORD-2026-0491-8A7F", label: "COPY ORDER ID", copied: "COPIED" },
  hold: {
    confirm: "[HOLD TO CONFIRM]",
    erase: "[HOLD TO ERASE]",
    estop: "[HOLD FOR E-STOP]",
    confirmed: "CONFIRMED: {n}",
  },
  loading: { submit: "SUBMIT", sync: "SYNC", processing: "PROCESSING", toggle: "TOGGLE LOADING", done: "DONE" },
  keycap: {
    esc: "ESC",
    cmd: "CMD",
    shift: "SHIFT",
    rec: "REC",
    play: "PLAY",
    opt: "OPT",
    enter: "ENTER",
    space: "SPACE",
    r: "R",
    s: "S",
    plus: "+",
    last: "LAST KEY: {key}",
  },
};
