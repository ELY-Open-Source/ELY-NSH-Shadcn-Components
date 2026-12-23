// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  pull: {
    label: "Telemetry sync feed",
    pull: "PULL TO SYNC",
    release: "RELEASE TO SYNC",
    loading: "SYNCING...",
    done: "SYNCED AT {time}",
    items: "CH 01 PREAMP // +24.0 DB | CH 02 LINE // -6.2 DB | ADAT CLOCK // 48.000 KHZ LOCKED | RAIL +48V // 48.02 V NOMINAL | CHASSIS TEMP // 38.4 C | PRESET SLOT 04 // DRUM BUS",
  },
  swipe: {
    label: "Recorded take list",
    titles: "TAKE 01 // DRUMS | TAKE 02 // BASS | TAKE 03 // SYNTH | TAKE 04 // MASTER",
    details: "48 kHz 24-bit, 8ch balanced XLR | 48 kHz 24-bit, DI line stage | 48 kHz 24-bit, stereo filter bus | 48 kHz 24-bit, limiter -0.3 dBFS",
    leading: "PIN",
    trailing: "EXPORT | DELETE",
    removed: "Deleted {title}.",
    undo: "UNDO",
  },
  largetitle: {
    title: "PATCHBAY",
    subtitle: "Rack A1 · 48 kHz ADAT locked",
    search: "Filter channels...",
    actions_a11y: "Add channel | Channel settings",
    rows: "CH 01 // KICK XLR | CH 02 // SNARE XLR | CH 03 // OVERHEAD L | CH 04 // OVERHEAD R | CH 05 // BASS DI | CH 06 // SYNTH L | CH 07 // SYNTH R | CH 08 // VOCAL MIC | AUX 01 // CUE MIX A | AUX 02 // REVERB SEND",
  },
  infinite: {
    label: "Console diagnostic stream",
    row: "FRAME #{n}",
    detail: "Sample {n} verified at 48 kHz.",
    loading: "LOADING MORE...",
    end: "END OF LOG",
    failed: "Could not load earlier log frames.",
    retry: "RETRY",
  },
  wheel: {
    label: "Preset and tempo picker",
    columns: "Preset | Tempo | Unit",
    presets: "INIT SINE | DRUM BUS | WARM TAPE | ACID BASS | VOCAL PRE | LAB FLAT | CLOCK SYNC | NOISE TEST",
    units: "BPM | MS | HZ",
  },
  kbtool: {
    label: "Form field navigation",
    prev_a11y: "Previous field",
    next_a11y: "Next field",
    done: "DONE",
    fields: "CHANNEL NAME | GAIN OFFSET | NOTES",
    placeholders: "Enter channel label... | +0.0 dB | Add bench note...",
  },
  sticky: {
    label: "Hardware signal directory",
    sections: "ANALOG IN | DIGITAL IO | OUTPUT BUSES | POWER RAILS",
    rows: "XLR 01 // PREAMP A | XLR 02 // PREAMP B | TRS 03 // LINE IN | ADAT 1 // OPTICAL IN | AES/EBU // COAX SYNC | WORD CLOCK // BNC IN | MAIN L/R // BALANCED | CUE MIX A // PHONES | AUX SEND // INSERT | +48V // PHANTOM RAIL | +12V // ANALOG RAIL | +5V // LOGIC RAIL",
  },
  onboarding: {
    titles: "CONNECT CONSOLE | LOCK WORD CLOCK | TRIM ZERO OFFSET | READY TO RECORD",
    bodies: "Plug ELY-01 into USB-C and verify all eight balanced XLR inputs appear on the bus. | Select internal TCXO or external ADAT optical sync at 48 kHz before arming channels. | Run the automated zero-offset routine to align every discrete Class-A preamp stage. | Your rack is calibrated and ready. Store snapshots in any of the 16 flash slots.",
    skip: "SKIP",
    next: "NEXT",
    start: "GET STARTED",
    page_a11y: "Page {n} of {total}",
  },
};
