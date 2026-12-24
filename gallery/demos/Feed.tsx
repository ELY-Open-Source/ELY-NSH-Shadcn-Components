import { signal, View } from "nsh";
import { Feed } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const AUTHORS = ["Maya Chen", "Jonas Lind", "Priya Patel", "Tomás Ruiz"];
const POSTS = copy.feed.posts.split(" | ");
const TIMES = copy.feed.times.split(" | ");

/** 0152 Feed: the button over the posts shows the newer ones, the one under them asks for more. */
export function Demo() {
  const waiting = signal(2);
  const loaded = signal(3);
  const shown = () => ({ authors: AUTHORS.slice(waiting()), posts: POSTS.slice(waiting()), times: TIMES.slice(waiting()) });
  return (
    <View class="gap-8">
      <Section title={copy.sections.variants}>
        <View class="w-full max-w-lg gap-10">
          <Feed label={copy.feed.label} authors={AUTHORS} posts={POSTS.slice(0, loaded())} times={TIMES} more={loaded() < POSTS.length ? copy.feed.load_more : ""} onMore={() => loaded.set(POSTS.length)} />
          <Feed label={copy.feed.label} authors={AUTHORS} posts={POSTS} times={TIMES} variant="cards" />
        </View>
      </Section>
      <Section title={copy.sections.states}>
        <View class="w-full max-w-lg">
          <Feed label={copy.feed.label} {...shown()} fresh={copy.feed.new_items} unread={waiting()} onReveal={() => waiting.set(0)} />
        </View>
      </Section>
    </View>
  );
}
