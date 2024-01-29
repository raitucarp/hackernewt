import { StoryKind } from "@/hooks/use-stories";
import { Metadata, ResolvingMetadata } from "next";
import { match } from "ts-pattern";
import { RealtimeStories } from "../../../stories";

type Props = {
  params: { kind: StoryKind; page: string };
};

export async function generateMetadata(
  { params: { kind, page } }: Props,
  parent: ResolvingMetadata
): Promise<Metadata> {
  const title = match(kind)
    .with("ask", () => "Ask Stories")
    .with("best", () => "Best Stories")
    .with("job", () => "Jobs")
    .with("new", () => "New Stories")
    .with("show", () => "Show HN")
    .otherwise(() => null);

  return {
    title: [title, "HackerNewt"].join(" | "),
  };
}

export default function Stories({ params: { kind, page } }: Props) {
  return <RealtimeStories kind={kind} page={parseInt(page, 10)} />;
}
