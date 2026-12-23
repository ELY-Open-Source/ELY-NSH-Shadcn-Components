import { type JSX, Text, View } from "nsh";

/** A labeled block of a demo. */
export function Section(props: { title: string; children: JSX.Element }) {
  return (
    <View class="gap-3">
      <Text class="text-sm font-medium text-muted-foreground">{props.title}</Text>
      {props.children}
    </View>
  );
}
