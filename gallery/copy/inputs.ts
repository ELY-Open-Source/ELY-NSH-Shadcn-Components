// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  field: {
    name: { label: "DEVICE NAME", placeholder: "Enter device name", hint: "Shown on the front panel and telemetry logs." },
    email: { label: "EMAIL ADDRESS", placeholder: "name@example.com", error: "Enter a valid email address." },
    phone: { label: "PHONE NUMBER", placeholder: "+1 (555) 014-8920" },
    url: { label: "ENDPOINT URL", placeholder: "https://api.example.com" },
    locked: { label: "SERIAL NUMBER", value: "ELY-0491-X8" },
    value: "SUBMITTED: {value}",
  },
  area: { label: "PATCH NOTES", placeholder: "Enter calibration or hardware notes...", hint: "Plain text only. Max 500 characters." },
  grow: { label: "SESSION LOG", placeholder: "Type a note. Expands as you write..." },
  password: {
    login: { label: "PASSWORD" },
    create: { label: "NEW PASSWORD", hint: "Password must contain at least 8 characters." },
    error: "Use at least 8 characters.",
    reveal: "TOGGLE PASSWORD",
  },
  search: {
    label: "SEARCH COMMANDS",
    placeholder: "Search commands or actions...",
    clear: "CLEAR SEARCH",
    items: "CALIBRATE DAC | EXPORT TELEMETRY | FLASH FIRMWARE | RESET OSCILLATOR | SET SAMPLE RATE | TOGGLE BUS POWER | RUN DIAGNOSTICS | LOCK FRONT PANEL",
    empty: "NO MATCHES",
    count: "{n} MATCHES",
  },
  otp: {
    label: "6-DIGIT OTP VERIFICATION",
    a11y: "6-DIGIT VERIFICATION CODE",
    expires: "EXPIRES IN {time}",
    resend: "RESEND IN {time}",
    verified: "VERIFIED: {code}",
  },
  pin: { label: "4-DIGIT ACCESS PIN", a11y: "4-DIGIT SECURITY PIN" },
  masked: {
    date: { label: "CALIBRATION DATE", mask: "####-##-##", hint: "Format: YYYY-MM-DD" },
    card: { label: "CARD NUMBER", mask: "#### #### #### ####" },
    phone: { label: "INTL PHONE", mask: "+1 (###) ###-####" },
    done: "COMPLETE: {value}",
  },
  affix: {
    freq: { label: "CARRIER FREQUENCY", placeholder: "120.50", suffix: "Hz" },
    price: { label: "LIMIT PRICE", prefix: "$", suffix: "USD" },
    site: { label: "CONSOLE HOST", prefix: "https://", placeholder: "panel.local" },
  },
  inline: {
    title: { value: "CHANNEL 01 — MASTER BUS", label: "EDIT CHANNEL TITLE", placeholder: "Untitled channel" },
    name: { value: "BENCH-04", label: "EDIT BENCH NAME" },
    saved: "SAVED: {value}",
  },
  tag: {
    label: "MODULE TAGS",
    add: "+ ADD TAG",
    placeholder: "New tag...",
    remove: "REMOVE {tag}",
    initial: "ANALOG | 48KHZ | STEREO | LOCKED",
    count: "{n} TAGS",
  },
};
