"use client";
import {
  CircleIndicator,
  CirclePagination,
} from "@/components/CirclePagination";
import { DataLoader } from "@/components/DataLoader";
import { StoryNavigation } from "@/components/Navigation";
import { UserStory } from "@/components/Story/UserStory";
import { StoryAvatar } from "@/components/StoryAvatar";
import { StoriesWrapper, StoriesWrapperScroll } from "@/components/Wrapper";
import { StoryKind, useStories } from "@/hooks/use-stories";
import {
  Circle,
  Divider,
  HStack,
  Icon,
  StackDivider,
  VStack,
} from "@chakra-ui/react";
import { chunk, range } from "lodash";
import { useParams } from "next/navigation";
import { FaList } from "react-icons/fa";
import { match, P } from "ts-pattern";

export default function Stories() {
  const { kind, page } = useParams<{ kind: StoryKind; page: string }>();
  const { stories, loading, error } = useStories(kind);

  const slice = match(kind)
    .returnType<number>()
    .with("top", () => 10)
    .with("best", () => 5)
    .with("new", () => 30)
    .with("ask", () => 5)
    .with("show", () => 10)
    .with("job", () => 10)
    .exhaustive();

  const $stories = (
    <DataLoader<number[]>
      onError={<>on error</>}
      onLoading={<>...</>}
      isLoading={loading}
      error={error}
      data={stories}
    >
      {stories!.slice(0, slice).map((storyId) => (
        <UserStory storyId={storyId} key={storyId} kind={kind} />
      ))}
    </DataLoader>
  );

  const storiesNav = (
    <DataLoader<number[]>
      onError={<>on error</>}
      onLoading={<>...</>}
      isLoading={loading}
      error={error}
      data={stories}
    >
      <StoryNavigation storyIds={stories!.slice(0, slice)} />
    </DataLoader>
  );

  const storiesPagination = (
    <DataLoader<number[]>
      onError={<>on error</>}
      onLoading={<>...</>}
      isLoading={loading}
      error={error}
      data={stories}
    >
      <CirclePagination pages={range(chunk(stories, slice).length)} />
    </DataLoader>
  );

  return (
    <>
      <StoriesWrapper>
        <StoriesWrapperScroll>{$stories}</StoriesWrapperScroll>
        {storiesNav}
      </StoriesWrapper>

      {storiesPagination}
    </>
  );
}
