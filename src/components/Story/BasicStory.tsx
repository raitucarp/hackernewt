"use client";

import { Story } from "@/hooks/use-item";
import { FC, Fragment } from "react";
import { UserComment } from "../Comment";
import _ from "lodash";
import {
  Badge,
  Box,
  Button,
  ButtonGroup,
  HStack,
  Heading,
  Icon,
  Link,
  Text,
  VStack,
} from "@chakra-ui/react";
import { StoryCommentWrapper } from "../Wrapper";
import { timeAgo } from "@/utils/time";
import { UserStoryMainWrapper, UserStoryWrapper } from "./StoryWrapper";
import { UserStoryStickyAvatar } from "./StoryAvatar";
import { FaArrowRight, FaDotCircle } from "react-icons/fa";
import { P, match } from "ts-pattern";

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
  return <Icon as={FaDotCircle} boxSize="3px" color="mauve.800" mx={2} />;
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
        <HStack divider={<DotSeparator />} alignItems="center" spacing={3}>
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

const hasReadMore = (commentsLength: number, index: number) => {
  const isMoreThan5 = commentsLength > 10 && commentsLength > 20;
  const isHalfOrThird = [4, 2].map((v) => Math.round(20 / v)).includes(index);

  return isMoreThan5 && isHalfOrThird;
};

const BasicStoryComments: FC<{ commentIds: number[] }> = ({ commentIds }) => {
  return match(commentIds)
    .with(P.nullish, () => null)
    .when(
      (commentIds) => commentIds.length <= 0,
      () => null
    )
    .otherwise(() => {
      const columnCount = commentIds.length <= 2 ? [1, 2, 2] : [1, 2, 3];

      return (
        <StoryCommentWrapper columnCount={columnCount}>
          {commentIds.slice(0, 20).map((commentId, index) => (
            <Fragment key={commentId}>
              {hasReadMore(commentIds.length, index) && (
                <Box display="block" p={3} mx="auto">
                  <HStack
                    p={2}
                    bgColor="mauveDarkA.50"
                    bgGradient="linear(to-br, mauveA.25, skyA.50)"
                    rounded="md"
                    justify="space-between"
                  >
                    <Text flex={1} fontSize="sm" userSelect="none">
                      story has {commentIds.length} comments
                    </Text>
                    <Button
                      rightIcon={<FaArrowRight />}
                      rounded="full"
                      size="xs"
                      variant="ghost"
                      colorScheme="sky"
                    >
                      read more
                    </Button>
                  </HStack>
                </Box>
              )}
              <UserComment commentId={commentId} />
            </Fragment>
          ))}
        </StoryCommentWrapper>
      );
    });
};

export const BasicStory: FC<Story> = (story) => {
  return (
    <UserStoryWrapper storyId={story.id}>
      <UserStoryStickyAvatar username={story.by} />
      <UserStoryMainWrapper>
        <StickyTitle {...story} />
        <BasicStoryComments commentIds={story.kids} />
      </UserStoryMainWrapper>
    </UserStoryWrapper>
  );
};
