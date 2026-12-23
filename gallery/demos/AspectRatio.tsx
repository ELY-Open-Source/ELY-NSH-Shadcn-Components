import { Image, Video, View } from "nsh";
import { AspectRatio } from "ely/shadcn";
import panel from "../assets/panel.png?url";
import scope from "../assets/scope.mp4";
import { copy } from "../copy/media";
import { Section } from "../section";

/** 0092 AspectRatio: the box holds its ratio at any width, ruled with crop marks. */
export function Demo() {
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-8 px-3">
          <AspectRatio label={copy.ratio.wide}>
            <Video src={scope} class="w-full h-full" muted repeat />
          </AspectRatio>
          <View class="w-48">
            <AspectRatio ratio={1} label={copy.ratio.square}>
              <Image src={panel} class="w-full h-full" />
            </AspectRatio>
          </View>
          <AspectRatio ratio={3} variant="plain">
            <Image src={panel} class="w-full h-full" />
          </AspectRatio>
        </View>
      </Section>
    </View>
  );
}
