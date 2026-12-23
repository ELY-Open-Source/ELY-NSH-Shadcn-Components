import { View } from "nsh";
import { Stack } from "ely/shadcn";
import { Box, Center, Container, Grid, HStack, SafeArea, VStack } from "../../ely/aliases";
import { copy } from "../copy/layout";
import { Section } from "../section";

const FRAME = "rounded-lg border border-border";
const SIZES = ["small", "default", "large"] as const;

/** A plain block, so that only the arrangement shows. */
function Block(props: { class?: string }) {
  return <View class={`h-10 min-w-10 rounded-md bg-muted ${props.class ?? ""}`} />;
}

/** 0098 Stack, with 0097 Box, 0099 HStack, 0100 VStack, 0101 Grid, 0104 Container, 0105 Center and 0107 SafeArea as its variants. */
export function Demo() {
  const blocks = (count: number, sized?: string) => Array.from({ length: count }, () => <Block class={sized} />);
  return (
    <View class="gap-8">
      <Section title="Stack">
        <Stack>{blocks(2)}</Stack>
      </Section>
      <Section title="Box">
        <View class={FRAME}>
          <Box>{blocks(1)}</Box>
        </View>
      </Section>
      <Section title="HStack">
        <HStack>
          <Block class="w-24" />
          <Block class="w-16" />
          <Block class="w-32" />
        </HStack>
      </Section>
      <Section title="VStack">
        <VStack>{blocks(3)}</VStack>
      </Section>
      <Section title="Grid">
        <Grid columns={3}>{blocks(6)}</Grid>
      </Section>
      <Section title="Container">
        <View class={`py-2 ${FRAME}`}>
          <Container>{blocks(1)}</Container>
        </View>
      </Section>
      <Section title="Center">
        <View class={`h-32 ${FRAME}`}>
          <Center>{blocks(1, "w-24")}</Center>
        </View>
      </Section>
      <Section title="SafeArea">
        <View class={`p-2 ${FRAME}`}>
          <SafeArea>{blocks(1)}</SafeArea>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <View class="gap-4">
          {SIZES.map((size) => (
            <HStack size={size}>{blocks(4, "w-16")}</HStack>
          ))}
        </View>
      </Section>
    </View>
  );
}
