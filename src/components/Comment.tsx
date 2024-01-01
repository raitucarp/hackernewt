"use client";

import { Comment, useComment, useStory } from "@/hooks/use-item";
import {
  Badge,
  Box,
  Button,
  Divider,
  HStack,
  Icon,
  Text,
  VStack,
} from "@chakra-ui/react";
import { FC, ReactNode } from "react";
import { decode } from "html-entities";
import { UserAvatar } from "./UserAvatar";
import { FaComment, FaCommentDots } from "react-icons/fa";
import { MarkdownText } from "./MarkdownText";
import { timeAgo } from "@/utils/time";

const StickyCommentHeader: FC<Comment> = ({ by, id, kids, time }) => {
  return (
    <HStack
      position="sticky"
      top="5.1rem"
      spacing={0}
      w="100%"
      bgColor="mauve.900"
      justify="space-between"
      zIndex={5}
    >
      <VStack alignItems="start" spacing={0} bgColor="mauve.900" flex={1}>
        <Text fontSize="sm" as="span" color="sage.400" fontWeight="700">
          {by}
        </Text>
        {time && (
          <Text fontSize="sm" as="span" color="slate.600">
            {timeAgo(time)}
          </Text>
        )}
      </VStack>
      <VStack alignItems="end" justify="start" spacing={1}>
        <Badge
          colorScheme="iris"
          right="0"
          top="0"
          fontSize="xs"
          variant="subtle"
        >
          #{id}
        </Badge>
        {kids && (
          <Button
            leftIcon={<Icon as={FaCommentDots} />}
            colorScheme="sage"
            variant="ghost"
            size="xs"
          >
            {kids.length} replies
          </Button>
        )}
      </VStack>
    </HStack>
  );
};

const CommentWrapper: FC<{ children: ReactNode }> = ({ children }) => {
  return (
    <Box mb="1rem" w="100%" display="inline-block" rounded="lg">
      {children}
    </Box>
  );
};

export const UserComment: FC<{ commentId: number }> = ({ commentId }) => {
  const { data: comment } = useComment(commentId);
  return (
    <CommentWrapper>
      <HStack alignItems="stretch" h="100%" w="100%" rounded="lg" spacing={2}>
        <VStack position="relative">
          <VStack position="sticky" top="5.2rem" zIndex={5}>
            <UserAvatar username={comment?.by!} size="sm" />
          </VStack>
          <Divider
            orientation="vertical"
            borderWidth="1px"
            borderColor="mauveDark.400"
          />
        </VStack>
        <VStack
          wordBreak="break-word"
          alignItems="start"
          spacing={1}
          w="100%"
          position="relative"
        >
          <StickyCommentHeader {...comment!} />

          <MarkdownText textId={comment?.id.toString()!}>
            {comment?.text!}
          </MarkdownText>
        </VStack>
      </HStack>
    </CommentWrapper>
  );
};
