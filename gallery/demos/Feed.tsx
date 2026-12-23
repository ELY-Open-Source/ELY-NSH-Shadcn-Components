import { View } from "nsh";
import { Feed } from "ely/shadcn";
import { copy } from "../copy/data";
import { Section } from "../section";

const AUTHORS = copy.feed.authors.split(" | ");
const POSTS = copy.feed.posts.split(" | ");
const TIMES = copy.feed.times.split(" | ");

/** 0152 Feed: posts slide in; the new-posts key drops in when there are unread ones. */
export function Demo() {
  const feed = (unread: number, variant?: "cards") => (
    <Feed label={copy.feed.label} authors={AUTHORS} posts={POSTS} times={TIMES} more={copy.feed.load_more} fresh={copy.feed.new_items} unread={unread} variant={variant} />
  );
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-6">
          {feed(0)}
          {feed(0, "cards")}
        </View>
      </Section>
      <Section title={copy.sections.states}>{feed(3)}</Section>
    </View>
  );
}
