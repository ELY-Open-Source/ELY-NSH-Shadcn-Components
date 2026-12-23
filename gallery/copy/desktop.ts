// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  window: {
    title: "ELY-01 CONSOLE",
    document: "rack-a1 / slot-04.toml",
    edited: "MODIFIED",
  },
  wincontrols: {
    minimize_a11y: "Minimize window",
    maximize_a11y: "Maximize window",
    restore_a11y: "Restore window",
    close_a11y: "Close window",
  },
  statusbar: {
    label: "Console status bar",
    items: "MODE | CURSOR | CLOCK | SYNC",
    values: "PRECISION | LN 12, COL 04 | 48 KHZ | ADAT LOCKED",
    message: "Preset slot 04 saved to onboard flash.",
  },
  splitpane: {
    handle_a11y: "Resize split panes",
    panes: "CHANNEL MATRIX | SIGNAL SCOPE",
    bodies: "Eight balanced analog inputs routed to main and cue buses. | Real-time waveform monitor locked to external 48 kHz clock.",
  },
  dock: {
    label: "Dockable console panels",
    panels: "MIXER | PATCHBAY | SCOPE | METERS | LOGS",
    bodies: "Eight channel strips with discrete gain control. | Balanced XLR and ADAT optical routing grid. | Dual-trace oscilloscope at 48 kHz sample rate. | Peak headroom and clip hold across all buses. | Timestamped rail, clock, and calibration events.",
    close_a11y: "Close {panel} panel",
    drop: "DROP TO DOCK",
  },
  documents: {
    label: "Open calibration files",
    names: "slot-04.toml | rack-a1-cal.toml | clock.rs | pinout-rev4.md",
    bodies: "Active drum bus preset with +24 dB preamp and soft limiter. | Zero-offset trim table verified across all eight channels. | Internal TCXO watchdog and ADAT optical failover routine. | Balanced XLR, TRS, and DB-25 rear patchbay wiring notes.",
    close_a11y: "Close {name}",
    new_a11y: "New document tab",
    edited_a11y: "{name}, unsaved changes",
    empty: "No open documents.",
  },
  inspector: {
    label: "Module inspector",
    sections: "PREAMP | POWER | CLOCK",
    fields: "GAIN | PAD | HPF | PHASE | RAIL | TEMP | SOURCE | JITTER",
    values: "+24.0 DB | -20 DB | 80 HZ | NORMAL | +48.0 V | 38.4 C | ADAT | 9.2 PS",
    empty: "Select a module to inspect settings.",
  },
  tray: {
    tooltip: "ELY-01 Console",
    title: "48 KHZ",
    items: "OPEN CONSOLE | MUTE ALL | CALIBRATE | PREFERENCES | QUIT ELY-01",
    trigger_a11y: "Open tray menu",
  },
  shortcuts: {
    title: "KEYBOARD SHORTCUTS",
    search_placeholder: "Filter shortcuts...",
    groups: "TRANSPORT | CONSOLE | WINDOW",
    actions: "Start or stop playback | Arm selected channel | Reset peak hold meters | Save active preset slot | Run zero-offset calibration | Open command palette | Toggle inspector panel | Switch to next document tab | Close active window",
    keys: "SPACE | CTRL+R | CTRL+SHIFT+R | CTRL+S | CTRL+SHIFT+C | CTRL+K | CTRL+I | CTRL+TAB | CTRL+W",
    empty: "No shortcuts match {query}.",
    close_a11y: "Close shortcut help",
  },
  prefs: {
    title: "PREFERENCES",
    categories: "AUDIO | APPEARANCE | HARDWARE | TELEMETRY",
    rows: "SAMPLE RATE | BUFFER SIZE | USE SYSTEM APPEARANCE | REDUCE MOTION | PHANTOM SAFETY LOCK | ENCODER FINE STEP | LOG RAIL TELEMETRY | ANONYMOUS DIAGNOSTICS",
    hints: "Default internal clock rate for new sessions. | Audio interface frame buffer in samples. | Switch automatically between light and dark modes. | Minimize transitions and keep only progress feedback. | Require confirmation before enabling +48V phantom rails. | Hold Shift while turning rotary encoders for 0.1 dB. | Record voltage and thermal readings every second. | Share crash traces to improve firmware stability.",
    rate_choices: "48 KHZ | 96 KHZ | 192 KHZ",
    buffer_choices: "32 | 64 | 128",
    reset: "RESET DEFAULTS",
    close_a11y: "Close preferences",
  },
};
