"use client";

import { Story, useStory } from "@/hooks/use-item";
import { FC, memo } from "react";
import _ from "lodash";
import { StoryKind } from "@/hooks/use-stories";
import { match } from "ts-pattern";
import { DataLoader } from "../DataLoader";
import { AskStory } from "./AskStory";
import { BasicStory } from "./BasicStory";
import { NewStory } from "./NewStory";

const UserStoryMatcher: FC<{ story: Story; kind?: StoryKind }> = ({
  story,
  kind = "top",
}) => {
  return match(kind)
    .with("ask", () => <AskStory {...story} />)
    .with("new", () => <NewStory {...story} />)
    .otherwise(() => <BasicStory {...story} />);
};

export const UserStory: FC<{ storyId: number; kind?: StoryKind }> = memo(
  ({ storyId, kind = "top" }) => {
    const { story, loading, error } = useStory(storyId);

    return (
      <DataLoader<Story>
        onError={<>error</>}
        onLoading={<>loading</>}
        data={story}
        error={error}
        isLoading={loading}
      >
        <UserStoryMatcher story={story!} kind={kind} />
      </DataLoader>
    );
  }
);
