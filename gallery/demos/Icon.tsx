import { type JSX, Text, View } from "nsh";
import { Icon } from "ely/shadcn";
import { copy } from "../copy/media";
import { Section } from "../section";

const COLORS = ["current", "muted", "primary", "destructive"] as const;
const SIZES = ["small", "default", "large"] as const;
const GLYPHS = [
  "plus", "minus", "close", "check", "search", "more", "menu", "home", "settings", "sliders", "edit", "copy", "trash", "undo", "redo",
  "arrowLeft", "arrowRight", "arrowUpRight", "chevronUp", "chevronDown", "chevronLeft", "chevronRight", "chevronsUpDown", "expand", "collapse",
  "info", "success", "warning", "alert", "loader", "bell", "eye", "eyeOff", "lock", "star", "heart", "bookmark", "tag", "pin",
  "user", "users", "mail", "chat", "reply", "send", "smile", "calendar", "clock", "globe", "link", "branch", "activity", "terminal", "code",
  "file", "folder", "image", "attach", "upload", "download", "print", "creditCard", "logOut", "sun", "moon", "panelLeft", "grid", "screen",
  "play", "pause", "stop", "record", "previous", "next", "loop", "turn", "turnBack", "volume", "volumeOff", "mic", "micOff", "captions",
  "camera", "cameraOff", "flash", "hangup", "pointer", "pen", "eraser", "line", "rect", "ellipse", "type", "eyedropper", "case", "word", "regex",
  "maximize", "restore", "power", "keyboard", "command", "option", "shift", "enter",
] as const;

/** 0090 Icon: its colors and sizes, and every glyph with the name `glyph` takes. */
export function Demo() {
  const named = (icon: JSX.Element, name: string) => (
    <View class="flex-row items-center gap-2">
      {icon}
      <Text class="text-sm text-muted-foreground">{name}</Text>
    </View>
  );
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="flex-row flex-wrap gap-6">{COLORS.map((variant) => named(<Icon glyph="activity" variant={variant} />, variant))}</View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="flex-row flex-wrap items-center gap-6">{SIZES.map((size) => named(<Icon glyph="activity" size={size} />, size))}</View>
      </Section>
      <Section title={copy.icon.glyphs}>
        <View class="grid grid-cols-[repeat(auto-fill,minmax(8.5rem,1fr))] gap-x-4 gap-y-5">{GLYPHS.map((glyph) => named(<Icon glyph={glyph} />, glyph))}</View>
      </Section>
    </View>
  );
}
