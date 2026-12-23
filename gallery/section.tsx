import { type JSX, Text, View } from "nsh";
import { specimen } from "./state";

/** A labeled block of a demo; of a specimen only the first shows, without its label. */
export function Section(props: { title: string; children: JSX.Element }) {
  if (specimen()) return <View class="hidden flex-col first:flex">{props.children}</View>;
  return (
    <View class="gap-3">
      <Text class="text-sm font-medium text-muted-foreground">{props.title}</Text>
      {props.children}
    </View>
  );
}
