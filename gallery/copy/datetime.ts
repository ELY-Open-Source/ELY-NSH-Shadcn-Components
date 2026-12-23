// Writer's copy, verbatim.
import { shared } from "./shared";

export const copy = {
  ...shared,
  calendar: {
    label: "Launch date calendar",
    prev_a11y: "Previous month",
    next_a11y: "Next month",
    weekdays: "Sun | Mon | Tue | Wed | Thu | Fri | Sat",
    months: "January | February | March | April | May | June | July | August | September | October | November | December",
    range_label: "Report date range calendar",
    months_short: "Jan | Feb | Mar | Apr | May | Jun | Jul | Aug | Sep | Oct | Nov | Dec",
  },
  datepicker: {
    label: "Launch date",
    range_label: "Usage report range",
    time_label: "Scheduled deploy",
    clear_a11y: "Clear date",
    time: "Time",
    placeholder: "Select a date...",
    range_placeholder: "Select date range...",
  },
  timepicker: {
    label: "Daily backup",
    period_label: "Daily report",
    seconds_label: "Log start time",
  },
  monthpicker: {
    label: "Invoice month picker",
    year_label: "Report year picker",
    prev_a11y: "Previous year",
    next_a11y: "Next year",
    prev_page_a11y: "Previous 12 years",
    next_page_a11y: "Next 12 years",
  },
  weekview: {
    label: "Platform team week schedule",
    day_label: "Daily schedule",
    now_a11y: "Current time",
    events: "Sprint planning / Core platform | Design review / Dashboard UI | One-to-one / Engineering sync | DB migration / Primary cluster | Release window / Production deploy | Incident review / Checkout latency | On-call handoff / Europe to US | Team demo / New log viewer",
  },
  agenda: {
    label: "Upcoming team events",
    empty: "No upcoming events.",
    today: "Today",
    events: "Platform standup / Daily engineering check-in | Release v2.4 to production / Promote build from main branch | TLS certificate renewal / Automated check for acme.dev | Monthly invoice due / Pro plan usage and add-ons | Quarterly security audit / Review access logs and secrets | On-call rotation handoff / Primary responder shift change",
  },
  timezone: {
    label: "Team time zone",
    placeholder: "Select time zone...",
    clear_a11y: "Clear time zone",
    zones: "UTC | London | Berlin | Dubai | Mumbai | Singapore | Tokyo | Sydney | Honolulu | Los Angeles | New York | São Paulo",
    search: "Search time zones...",
    empty: "No time zones found.",
  },
  countdown: {
    label: "Planned maintenance",
    units: "Days | Hours | Minutes | Seconds",
    done: "Maintenance in progress",
    inline_label: "Trial ends in",
    units_short: "d | h | m | s",
    done_label: "Deployment freeze",
    done_words: "Deployments resumed",
  },
  size: {
    small: "Small",
    default: "Default",
    large: "Large",
  },
};
