// Writer's copy, verbatim.
import { shared } from "./shared";

export { fill } from "./shared";

export const copy = {
  ...shared,
  field: {
    name: {
      label: "Project name",
      placeholder: "acme-web",
      hint: "Used in preview and production deployment URLs.",
      error: "Use only lowercase letters, numbers, and hyphens.",
    },
    email: {
      label: "Email address",
      placeholder: "alex@example.com",
      error: "Enter a valid email address.",
    },
    phone: {
      label: "Phone number",
      placeholder: "+1 (555) 014-8920",
    },
    url: {
      label: "Webhook URL",
      placeholder: "https://example.com/webhooks",
    },
    locked: {
      label: "Project ID",
    },
  },
  area: {
    label: "Release notes",
    placeholder: "Describe what changed...",
    hint: "Supports Markdown formatting.",
    error: "Add a release summary before publishing.",
    sample: "Upgraded the build runtime to Node.js 22. Reduced cold-start latency on checkout API routes by 35%.",
  },
  grow: {
    label: "Deployment comment",
    placeholder: "Leave a note for your team...",
  },
  password: {
    login: {
      label: "Password",
      error: "That password is incorrect.",
    },
    create: {
      label: "New password",
      hint: "Use at least 8 characters.",
    },
    words: "Show password | Weak | Fair | Good | Strong",
  },
  search: {
    label: "Search projects",
    placeholder: "Search projects...",
    clear: "Clear search",
    empty: "No matching projects.",
  },
  otp: {
    label: "Verification code",
    hint: "We sent a 6-digit code to {email}.",
    error: "The code is invalid or has expired.",
  },
  pin: {
    label: "Approval PIN",
  },
  masked: {
    card: {
      label: "Card number",
      error: "Enter the full card number.",
    },
    phone: {
      label: "Billing phone",
    },
    expiry: {
      label: "Expiration date",
      hint: "Enter the month and last two digits of the year.",
    },
  },
  inline: {
    title: {
      label: "Edit project name",
      placeholder: "Add a project name...",
    },
    description: {
      label: "Edit project description",
      value: "Customer storefront and checkout",
      placeholder: "Add a short description...",
    },
  },
  tag: {
    label: "Project tags",
    placeholder: "Add tag...",
    remove: "Remove {tag}",
    initial: "Production | Edge | API | Marketing",
  },
  size: {
    small: "Small",
    default: "Default",
    large: "Large",
  },
  letters: {
    label: "Team invite code",
  },
  affix: {
    domain: {
      label: "Production domain",
      placeholder: "app.example.com",
    },
    url: {
      label: "Project subdomain",
    },
    budget: {
      label: "Monthly spend limit",
      hint: "We email the team when spend reaches 80%.",
    },
  },
};
