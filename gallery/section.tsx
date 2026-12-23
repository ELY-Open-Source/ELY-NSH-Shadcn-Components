import { type JSX, Text, View } from "nsh";

/** A labeled block of a demo. */
export function Section(props: { title: string; children: JSX.Element }) {
  return (
    <View class="gap-2">
      <Text class="font-mono text-xs font-medium uppercase text-muted-foreground">{props.title}</Text>
      {props.children}
    </View>
  );
}
