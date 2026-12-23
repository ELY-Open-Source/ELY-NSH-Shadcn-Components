import { Text, View } from "nsh";
import { CopyButton } from "ely/shadcn";
import { HStack } from "../../ely/aliases";
import { copy } from "../copy/buttons";
import { Section } from "../section";

const ID = "dpl_7Gw5ZMXq9V3k";
const URL = "https://acme-web.example.com";

/** 0008 CopyButton: copies a value; its glyph turns into a check for a moment. */
export function Demo() {
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-sm gap-6">
          <View class="gap-2">
            <Text class="text-sm font-medium text-foreground">{copy.copy.url}</Text>
            <View class="flex-row items-center gap-2">
              <View class="h-9 flex-1 justify-center rounded-md border border-input px-3">
                <Text class="truncate font-mono text-sm text-foreground">{URL}</Text>
              </View>
              <CopyButton value={URL} label={copy.copy.copyUrl} />
            </View>
          </View>
          <View class="flex-row flex-wrap items-center gap-2">
            <Text class="text-sm text-muted-foreground">{copy.copy.id}</Text>
            <Text class="font-mono text-sm text-foreground">{ID}</Text>
            <CopyButton value={ID} label={copy.copy.copyId} variant="ghost" size="small" />
          </View>
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <CopyButton value={ID} label={copy.copy.copyId} size="small" />
          <CopyButton value={ID} label={copy.copy.copyId} />
          <CopyButton value={ID} label={copy.copy.copyId} size="large" />
        </HStack>
      </Section>
    </View>
  );
}
