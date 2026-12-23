// Writer's copy, verbatim.
import { shared } from "./shared";

export const copy = {
  ...shared,
  icon: {
    glyphs: "Glyphs",
  },
  image: {
    alt: "Social preview card for acme-web",
    caption: "Social preview card generated automatically at build time.",
    broken_alt: "Deployment screenshot",
    fallback: "Image unavailable",
  },
  avatars: {
    label: "Project members",
    more: "{n} more",
  },
  logo: {
    tagline: "360 components for NSH",
  },
  thumb: {
    items: "First deploy | Preview URLs | Custom domains | Edge functions",
    selected: "{label}, selected",
  },
  qr: {
    caption: "Scan to open the preview on your phone.",
    label: "QR code for acme-web preview",
  },
  barcode: {
    label: "Invoice barcode",
  },
  video: {
    title: "Release keynote",
    live: "Live",
    paused: "Paused",
    play: "Play video",
    pause: "Pause video",
  },
};
