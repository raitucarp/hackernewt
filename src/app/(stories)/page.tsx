"use client";
import { UserStory } from "@/components/Story";
import { useStories } from "@/hooks/use-stories";
import { VStack } from "@chakra-ui/react";

export default function Home() {
  const { stories, loading, error } = useStories("top");

  if (loading || !stories) return null;

  return (
    <VStack overflowY="scroll" w="100%" flex={1} spacing={4}>
      {stories.slice(0, 10).map((storyId) => (
        <UserStory storyId={storyId} key={storyId} />
      ))}
    </VStack>
  );
}
