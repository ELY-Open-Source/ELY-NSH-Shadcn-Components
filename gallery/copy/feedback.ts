// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  badge: {
    new: "NEW",
    beta: "BETA",
    live: "LIVE",
    count: "{n} ALERTS",
  },
  tagchip: {
    items: "XLR IN 1 | TRS OUT | ADAT OPT | MIDI THRU",
    remove: "REMOVE {label}",
  },
  status: {
    online: "ONLINE",
    idle: "IDLE",
    busy: "BUSY",
    offline: "OFFLINE",
  },
  spinner: {
    label: "SYNCING",
  },
  progress: {
    label: "FIRMWARE FLASH",
    value: "{value}%",
    scan: "SCANNING BUS",
  },
  ring: {
    label: "BUFFER",
    value: "{value}%",
  },
  skeleton: {
    label: "LOADING PANEL",
  },
  tooltip: {
    trigger: "PAD -20",
    text: "Attenuate mic input by 20 dB before the preamp stage.",
  },
  alert: {
    info_title: "CLOCK SOURCE CHANGED",
    success_title: "CALIBRATION COMPLETE",
    warning_title: "HEADROOM LOW",
    danger_title: "RAIL FAULT DETECTED",
    info_body: "Word clock switched to external ADAT input at 48 kHz.",
    success_body: "All eight converter channels passed zero-offset verification.",
    warning_body: "Input bus A peaked at -0.4 dBFS; engage pad or lower gain.",
    danger_body: "Phantom +48V rail dropped under load and outputs were muted.",
    action: "INSPECT",
    dismiss: "DISMISS",
  },
  toast: {
    trigger: "SAVE PRESET",
    title: "PRESET STORED",
    body: "Slot 04 written to ELY-01 onboard flash memory.",
    action: "UNDO",
    dismiss: "DISMISS",
  },
  empty: {
    title: "NO RECORDED TAKES",
    body: "Arm a channel and press REC to capture audio directly to internal storage.",
    action: "ARM CHANNEL 01",
  },
  indicator: {
    target: "ALERTS",
    label: "{n} UNREAD",
  },
  led: {
    power: "PWR",
    sync: "SYNC",
    clip: "CLIP",
    midi: "MIDI",
    on: "ON",
    off: "OFF",
  },
  counter: {
    label: "TAKES LOGGED",
  },
  snackbar: {
    trigger: "CLEAR METERS",
    message: "Peak hold indicators reset on all channels.",
    action: "UNDO",
  },
};
