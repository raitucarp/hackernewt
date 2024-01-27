"use client";

import { Story, useStory } from "@/hooks/use-item";
import { FC, memo } from "react";
import _, { sample } from "lodash";
import { StoryKind } from "@/hooks/use-stories";
import { match } from "ts-pattern";
import { DataLoader } from "../DataLoader";
import { AskStory } from "./AskStory";
import { BasicStory } from "./BasicStory";
import { NewStory } from "./NewStory";
import {
  AskStorySkeleton,
  BasicStorySkeleton,
  NewStorySkeleton,
} from "../Loader/StorySkeleton";

const UserStoryMatcher: FC<{ story: Story; kind?: StoryKind }> = ({
  story,
  kind = "top",
}) => {
  return match(kind)
    .with("ask", () => <AskStory {...story} />)
    .with("new", () => <NewStory {...story} />)
    .otherwise(() => <BasicStory {...story} />);
};

const UserStoryLoading: FC<{ kind: StoryKind }> = ({ kind }) => {
  return match(kind)
    .with("ask", () => <AskStorySkeleton />)
    .with("new", () => <NewStorySkeleton />)
    .otherwise(() => <BasicStorySkeleton />);
};

export const UserStory: FC<{ storyId: number; kind?: StoryKind }> = memo(
  ({ storyId, kind = "top" }) => {
    const { story, loading, error } = useStory(storyId);

    return (
      <DataLoader<Story>
        onError={<>error</>}
        onLoading={<UserStoryLoading kind={kind} />}
        data={story}
        error={error}
        isLoading={loading}
      >
        <UserStoryMatcher story={story!} kind={kind} />
      </DataLoader>
    );
  }
);
