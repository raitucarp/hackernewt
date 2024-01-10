"use client";

import { StoryKind } from "@/hooks/use-stories";
import { Spinner } from "@chakra-ui/react";
import { FC } from "react";
import { match } from "ts-pattern";

export const LoadingStoriesSpinner: FC<{ kind: StoryKind }> = ({ kind }) => {
  return match(kind)
    .with("ask", () => <>...</>)
    .otherwise(() => <Spinner />);
};
