"use client";

import { Story } from "@/hooks/use-item";
import { FC } from "react";
import { AskComment } from "../Comment";
import _ from "lodash";
import {
  Box,
  Circle,
  Divider,
  HStack,
  Heading,
  StackDivider,
  Text,
  VStack,
} from "@chakra-ui/react";
import { StoryCommentWrapper } from "../Wrapper";
import { timeAgo } from "@/utils/time";
import { MarkdownText } from "../MarkdownText";
import { AskedByUserInfo } from "../UserInfo";
import { UserStoryWrapper } from "./StoryWrapper";

const AskStoryHeading: FC<Story> = (story) => {
  const title = story.title.replace(/Ask\sHN\:/gi, "");
  return (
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
  );
};

export const AskStory: FC<Story> = (story) => {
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
        <AskStoryHeading {...story} />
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
