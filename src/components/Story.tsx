"use client";

import { Story, useStory } from "@/hooks/use-item";
import { FC, ReactNode } from "react";
import { AskComment, UserComment } from "./Comment";
import _ from "lodash";
import {
  Badge,
  Box,
  Button,
  ButtonGroup,
  Circle,
  Divider,
  HStack,
  Heading,
  Link,
  SimpleGrid,
  StackDivider,
  StackProps,
  Tag,
  TagLabel,
  TagLeftIcon,
  Text,
  VStack,
} from "@chakra-ui/react";
import { UserAvatar, UserAvatarLink } from "./UserAvatar";
import { AboutUserPopover } from "./AboutUserPopover";
import { StoryCommentWrapper } from "./Wrapper";
import { timeAgo } from "@/utils/time";
import { StoryKind } from "@/hooks/use-stories";
import { match } from "ts-pattern";
import { DataLoader } from "./DataLoader";
import { MarkdownText } from "./MarkdownText";
import { User, useAboutUser } from "@/hooks/use-user";
import { FaCircle, FaCommentDots, FaRegSmile } from "react-icons/fa";
import { AskedByUserInfo } from "./UserInfo";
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

const UserStoryWrapper: FC<
  StackProps & { children: ReactNode; storyId: number }
> = ({ children, storyId, ...props }) => {
  return (
    <HStack
      w="100%"
      position="relative"
      spacing={0}
      alignItems="stretch"
      bgColor="mauve.900"
      id={`story-${storyId}`}
      {...props}
      // bgGradient="linear(to-br, mauve.900, mauveA.600)"
    >
      {children}
    </HStack>
  );
};

const UserStoryStickyAvatar: FC<{ username: string }> = ({ username }) => {
  return (
    <VStack alignItems="center" justify="start" position="relative">
      <StickyUserAvatar by={username} />
      <Divider orientation="vertical" />
    </VStack>
  );
};

const UserStoryMainWrapper: FC<{ children: ReactNode }> = ({ children }) => {
  return (
    <VStack flex={1} alignItems="start" justify="start" spacing={0}>
      {children}
    </VStack>
  );
};

const BasicStory: FC<Story> = (story) => {
  return (
    <UserStoryWrapper storyId={story.id}>
      <UserStoryStickyAvatar username={story.by} />
      <UserStoryMainWrapper>
        <StickyTitle {...story} />
        {story.kids && story.kids.length > 0 && (
          <StoryCommentWrapper>
            {story.kids.slice(0, 20).map((commentId) => (
              <UserComment key={commentId} commentId={commentId} />
            ))}
          </StoryCommentWrapper>
        )}
      </UserStoryMainWrapper>
    </UserStoryWrapper>
  );
};

const AskStory: FC<Story> = (story) => {
  const title = story.title.replace(/Ask\sHN\:/gi, "");
  return (
    <UserStoryWrapper storyId={story.id}>
      <VStack
        w="100%"
        mx={10}
        p={2}
        px={3}
        border="1px solid"
        borderColor="mauveDark.100"
      >
        <VStack
          w="100%"
          alignItems="start"
          borderBottom="1px solid"
          borderColor="mauveDark.300"
          spacing={0}
          py={3}
          position="sticky"
          bgColor="mauve.900"
          zIndex={35}
          top="0"
        >
          <Heading fontWeight="400" fontSize="3xl" color="white">
            {title}
          </Heading>
          <HStack
            spacing={3}
            divider={<StackDivider borderColor="mauveDark.200" />}
            w="100%"
          >
            <Text as="span" color="sage.500" fontSize="sm">
              asked {timeAgo(story.time)}
            </Text>
            {story.score && story.score > 0 && (
              <Text as="span" color="sage.500" fontSize="sm">
                {story.score} votes
              </Text>
            )}
            {story.kids && story.kids.length > 0 && (
              <Text as="span" fontSize="sm" color="mauve.500">
                {story.kids.length} replies
              </Text>
            )}
            {story.descendants && (
              <Text as="span" fontSize="sm" color="mauve.500">
                {story.descendants} discussions
              </Text>
            )}
            <Text as="span" color="irisDark.800" fontSize="sm">
              #{story.id}
            </Text>
          </HStack>
        </VStack>
        <HStack w="100%" alignItems="start">
          <VStack height="100%" alignItems="center">
            <Circle fontSize="xl" p={2} size="3rem" bgColor="mauveDark.100">
              {story.score}
            </Circle>
            <Divider
              orientation="vertical"
              flex={1}
              border="1px solid"
              borderColor="mauveDark.300"
            />
          </VStack>
          <VStack
            alignItems="start"
            divider={<StackDivider borderColor="mauveDark.200" />}
            spacing={0}
            w="100%"
          >
            <Box w="100%">
              <HStack justify="end" float="right" ml="3rem">
                <AskedByUserInfo username={story.by} />
              </HStack>
              <MarkdownText
                textId={story.id.toString()!}
                indicator={false}
                fontSize="large"
                lineHeight="unset"
                textIndent="0"
                color="mauve.400"
                marginBlockEnd="1.5rem"
              >
                {story.text!}
              </MarkdownText>
            </Box>
            {story.kids && story.kids.length > 0 && (
              <StoryCommentWrapper
                p="0"
                sx={{
                  columnCount: [1, 2],
                  columnGap: "2rem",
                  columnRule:
                    "1px solid  var(--hackernewt-colors-mauveDark-300)",
                }}
              >
                {story.kids.slice(0, 10).map((commentId) => (
                  <AskComment commentId={commentId} key={commentId} />
                ))}
              </StoryCommentWrapper>
            )}
          </VStack>
        </HStack>
      </VStack>
    </UserStoryWrapper>
  );
};

const UserStoryMatcher: FC<{ story: Story; kind: StoryKind }> = ({
  story,
  kind,
}) => {
  return match(kind)
    .with("ask", () => <AskStory {...story} />)
    .otherwise(() => <BasicStory {...story} />);
};

export const UserStory: FC<{ storyId: number; kind: StoryKind }> = ({
  storyId,
  kind,
}) => {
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
};
