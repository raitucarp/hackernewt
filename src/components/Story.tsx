"use client";

import { Story, useStory } from "@/hooks/use-item";
import { FC } from "react";
import { UserComment } from "./Comment";
import _ from "lodash";
import {
  Box,
  Divider,
  HStack,
  Heading,
  Link,
  Text,
  VStack,
} from "@chakra-ui/react";
import { UserAvatar } from "./UserAvatar";
import { AboutUserPopover } from "./AboutUserPopover";
import { StoryCommentWrapper } from "./Wrapper";
// import { createAvatar } from "@dicebear/core";
// import {  } from "@dicebear/collection";

const StoryTitle: FC<{ children: string }> = ({ children: title }) => {
  const isShowHN = title.match(/show hn\:/gi);
  const $title = isShowHN ? title.replace(/show hn\:/gi, "") : title;
  return (
    <Heading
      fontSize="2xl"
      fontWeight="400"
      color={isShowHN ? "orange.200" : "slate.200"}
    >
      {$title}
    </Heading>
  );
};

const StickyTitle: FC<Story> = ({ by, title, url }) => {
  return (
    <VStack
      alignItems="start"
      spacing={0}
      position="sticky"
      top={0}
      w="100%"
      bgColor="mauve.900"
      zIndex={6}
      minH="5rem"
      py={2}
    >
      <Text fontSize="sm" color="mauve.500">
        {by}
      </Text>
      <StoryTitle>{title}</StoryTitle>
      {url && (
        <Link
          target="_blank"
          href={url}
          isExternal
          fontSize="xs"
          color="green.400"
        >
          {url}
        </Link>
      )}
    </VStack>
  );
};

const StickyUserAvatar: FC<Pick<Story, "by">> = ({ by }) => {
  return (
    <VStack
      alignItems="center"
      spacing={0}
      position="sticky"
      top={0}
      zIndex={7}
      py={3}
      px={3}
      bgColor="mauveA.300"
      justify="center"
    >
      <AboutUserPopover username={by}>
        <UserAvatar username={by} position="sticky" top={0} />
      </AboutUserPopover>
    </VStack>
  );
};

export const UserStory: FC<{ storyId: number }> = ({ storyId }) => {
  const { data } = useStory(storyId);

  if (!data) return null;

  return (
    <HStack
      w="100%"
      position="relative"
      spacing={0}
      alignItems="stretch"
      bgColor="mauve.900"
      // bgGradient="linear(to-br, mauve.900, mauveA.600)"
    >
      <VStack alignItems="center" justify="start" position="relative">
        <StickyUserAvatar by={data.by!} />
        <Divider orientation="vertical" />
      </VStack>
      <VStack flex={1} alignItems="start" justify="start">
        <StickyTitle {...data} />
        {data.kids && data.kids.length > 0 && (
          <StoryCommentWrapper>
            {data.kids.slice(0, 20).map((commentId) => (
              <UserComment key={commentId} commentId={commentId} />
            ))}
          </StoryCommentWrapper>
        )}
      </VStack>
    </HStack>
  );
};
