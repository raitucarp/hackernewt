"use client";

import { Story, useStory } from "@/hooks/use-item";
import { FC } from "react";
import { UserComment } from "./Comment";
import _ from "lodash";
import {
  Badge,
  Box,
  Button,
  ButtonGroup,
  Divider,
  HStack,
  Heading,
  Link,
  Text,
  VStack,
} from "@chakra-ui/react";
import { UserAvatarLink } from "./UserAvatar";
import { AboutUserPopover } from "./AboutUserPopover";
import { StoryCommentWrapper } from "./Wrapper";
import { timeAgo } from "@/utils/time";
// import { createAvatar } from "@dicebear/core";
// import {  } from "@dicebear/collection";

const StoryTitle: FC<{ children: string }> = ({ children: title }) => {
  const isShowHN = title.match(/show hn\:/gi);
  const $title = isShowHN ? title.replace(/show hn\:/gi, "") : title;
  return (
    <Heading
      fontSize="xl"
      fontWeight="400"
      color={isShowHN ? "orange.200" : "slate.200"}
      noOfLines={1}
    >
      {$title}
    </Heading>
  );
};
const DotSeparator: FC = () => {
  return (
    <Text as="span" marginX="0.5rem" color="mauve.700" userSelect="none">
      .
    </Text>
  );
};

const StickyTitle: FC<Story> = ({
  by,
  title,
  url,
  time,
  score,
  descendants,
  kids,
  id,
}) => {
  return (
    <HStack
      position="sticky"
      top={-1}
      w="100%"
      bgColor="mauve.900"
      minH="5rem"
      zIndex={6}
      py={2}
      justify="space-between"
      alignItems="start"
      borderBottom="1px solid"
      borderColor="mauveDark.200"
    >
      <VStack alignItems="start" spacing={0}>
        <HStack divider={<DotSeparator />} alignItems="center">
          <Text as="span" fontSize="sm" color="mauve.400" fontWeight="bold">
            {by}
          </Text>
          <Text as="span" fontSize="sm" color="mauve.500">
            {timeAgo(time)}
          </Text>
        </HStack>
        <StoryTitle>{title}</StoryTitle>
        {url && (
          <Link
            target="_blank"
            href={url}
            isExternal
            fontSize="xs"
            color="green.400"
            noOfLines={1}
          >
            {url}
          </Link>
        )}
      </VStack>
      <HStack px={2} position="relative" h="100%">
        <Badge
          position="absolute"
          top="0"
          right="0"
          fontSize="md"
          colorScheme="sky"
        >
          #{id}
        </Badge>
        <ButtonGroup variant="ghost" size="md" spacing={0} alignSelf="end">
          {kids && kids.length > 0 && (
            <Button rounded="full">{kids.length} comments</Button>
          )}
          {typeof descendants !== "undefined" && descendants > 0 && (
            <Button rounded="full">{descendants} responses</Button>
          )}
          <Button rounded="full" colorScheme="sky">
            {score} vote
          </Button>
        </ButtonGroup>
      </HStack>
    </HStack>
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
        <UserAvatarLink username={by} position="sticky" top={0} />
      </AboutUserPopover>
    </VStack>
  );
};

export const UserStory: FC<{ storyId: number }> = ({ storyId }) => {
  const { story, loading, error } = useStory(storyId);

  if (loading || !story) return null;

  return (
    <HStack
      w="100%"
      position="relative"
      spacing={0}
      alignItems="stretch"
      bgColor="mauve.900"
      id={`story-${story.id}`}
      // bgGradient="linear(to-br, mauve.900, mauveA.600)"
    >
      <VStack alignItems="center" justify="start" position="relative">
        <StickyUserAvatar by={story.by!} />
        <Divider orientation="vertical" />
      </VStack>
      <VStack flex={1} alignItems="start" justify="start" spacing={0}>
        <StickyTitle {...story} />
        {story.kids && story.kids.length > 0 && (
          <StoryCommentWrapper>
            {story.kids.slice(0, 20).map((commentId) => (
              <UserComment key={commentId} commentId={commentId} />
            ))}
          </StoryCommentWrapper>
        )}
      </VStack>
    </HStack>
  );
};
