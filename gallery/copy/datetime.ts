// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  calendar: {
    label: "Studio booking calendar",
    prev_a11y: "Previous month",
    next_a11y: "Next month",
    weekdays: "SUN | MON | TUE | WED | THU | FRI | SAT",
    months: "JAN | FEB | MAR | APR | MAY | JUN | JUL | AUG | SEP | OCT | NOV | DEC",
    picked: "PICKED {date}",
  },
  datepicker: {
    label: "SESSION DATE",
    range_label: "BOOKING WINDOW",
    time_label: "CALIBRATION SLOT",
    clear_a11y: "Clear date",
    time: "TIME",
  },
  timepicker: {
    label: "SESSION START (24H)",
    period_label: "ALARM TIME (12H)",
    seconds_label: "TIMECODE SYNC",
  },
  monthpicker: {
    label: "CALIBRATION MONTH",
    year_label: "MAINTENANCE YEAR",
    prev_a11y: "Previous year",
    next_a11y: "Next year",
    prev_page_a11y: "Previous decade",
    next_page_a11y: "Next decade",
  },
  weekview: {
    label: "Weekly studio schedule",
    day_label: "Daily studio schedule",
    now_a11y: "Current time",
    events: "DRUM TRACKING / Room A, 8ch | VOCAL OVERDUB / Booth B | MIX REVISION / Control A | ZERO-OFFSET TRIM / Rack A1 | MASTERING PRINT / Suite C | ADAT LOOPBACK / Lab Bench",
    picked: "OPENED {title}",
  },
  agenda: {
    label: "Upcoming studio bookings",
    empty: "No scheduled studio sessions.",
    today: "TODAY",
    events: "PREAMP CALIBRATION / Rack A1, 09:00 | STRING QUARTET / Live Room A | SYNTH PATCHING / Control B | FIRMWARE FLASH / Unit 04 | BUS LIMITER TEST / Lab Bench | CLIENT PLAYBACK / Suite C",
    picked: "OPENED {title}",
  },
  timezone: {
    label: "CONSOLE TIME ZONE",
    placeholder: "Select time zone...",
    clear_a11y: "Clear time zone",
    zones: "UTC | LONDON | BERLIN | NEW YORK | LOS ANGELES | TOKYO | SHANGHAI | SYDNEY",
  },
  countdown: {
    label: "FIRMWARE WINDOW",
    units: "DAYS | HRS | MIN | SEC",
    done: "WINDOW CLOSED",
    restart: "RESTART",
  },
};
