"use client";

import { useStories } from "@/hooks/use-stories";
import { VStack } from "@chakra-ui/react";

export const JobList = () => {
  const { data, error } = useStories("job");
  return (
    <VStack
      alignItems="start"
      overflow="hidden"
      overflowY="scroll"
      wordBreak="break-word"
      flex={1}
      p={2}
    >
      <div>{data}</div>
    </VStack>
  );
};
