"use client";

import { CirclePagination } from "@/components/CirclePagination";
import { DataLoader } from "@/components/DataLoader";
import { StoriesSkeleton } from "@/components/Loader/StorySkeleton";
import { StoryNavigation } from "@/components/Navigation";
import { UserStory } from "@/components/Story/UserStory";
import {
  ShowWrapper,
  StoriesCardWrapper,
  StoriesWrapper,
  StoriesWrapperScroll,
} from "@/components/Wrapper";
import { StoryKind, useStories } from "@/hooks/use-stories";
import { chunk, range } from "lodash";
import { FC } from "react";
import { match } from "ts-pattern";

export const RealtimeStories: FC<{ kind: StoryKind; page: number }> = ({
  kind,
  page,
}) => {
  const { stories, loading, error } = useStories(kind);

  const slice = match(kind)
    .returnType<number>()
    .with("top", () => 10)
    .with("best", () => 5)
    .with("new", () => 30)
    .with("ask", () => 10)
    .with("show", () => 10)
    .with("job", () => 10)
    .exhaustive();

  const $stories = (
    <DataLoader<number[]>
      onError={<>on error</>}
      onLoading={<StoriesSkeleton kind={kind} />}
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

  const storiesNavKind = match(kind)
    .with("new", () => null)
    .with("show", () => null)
    .otherwise(() => storiesNav);

  const stories$ = match(kind)
    .with("new", () => <StoriesCardWrapper>{$stories}</StoriesCardWrapper>)
    .with("show", () => <ShowWrapper>{$stories}</ShowWrapper>)
    .otherwise(() => $stories);

  return (
    <>
      <StoriesWrapper>
        <StoriesWrapperScroll>{stories$}</StoriesWrapperScroll>
        {storiesNavKind}
      </StoriesWrapper>

      {storiesPagination}
    </>
  );
};
