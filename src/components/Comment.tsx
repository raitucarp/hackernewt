"use client";

import { Comment, useComment, useStory } from "@/hooks/use-item";
import {
  Badge,
  Box,
  BoxProps,
  Button,
  Divider,
  HStack,
  Icon,
  Text,
  VStack,
} from "@chakra-ui/react";
import { FC, ReactNode, memo } from "react";
import { decode } from "html-entities";
import { UserAvatarLink } from "./UserAvatar";
import { FaComment, FaCommentDots } from "react-icons/fa";
import { MarkdownText } from "./MarkdownText";
import { timeAgo } from "@/utils/time";
import { DataLoader } from "./DataLoader";
import { AnsweredByUser, AskedByUserInfo } from "./UserInfo";

const StickyCommentHeader: FC<Comment> = ({ by, id, kids, time }) => {
  return (
    <HStack
      position="sticky"
      top="4.8rem"
      spacing={0}
      w="100%"
      justify="space-between"
      zIndex={5}
      backdropFilter="blur(50px) opacity(300%) grayscale(100%)"
      // backdropBlur="7px"
      // backdropHueRotate="200deg"
      // bgGradient="linear(to-br, mauve.900, mauveA.300)"
      // boxShadow="-0px 1rem 5rem -1rem var(--hackernewt-colors-slateA-200);"
      p="0"
    >
      <VStack
        alignItems="start"
        spacing={0}
        // flex={1}
        backdropFilter="auto"
        backdropBlur="1rem"
      >
        <Text
          fontSize="sm"
          as="span"
          color="sage.400"
          fontWeight="700"
          textShadow="var(--hackernewt-colors-mauve-900) 1px 1px 2px, var(--hackernewt-colors-mauve-900) 1px 1px 1rem, var(--hackernewt-colors-mauve-900) 1px 1px 1rem, var(--hackernewt-colors-mauve-900) 1px 1px 2px"
        >
          {by}
        </Text>
        {time && (
          <Text
            fontSize="sm"
            as="span"
            color="slate.500"
            textShadow="var(--hackernewt-colors-mauve-900) 1px 1px 2px, var(--hackernewt-colors-mauve-900) 1px 1px 1rem, var(--hackernewt-colors-mauve-900) 1px 1px 1rem, var(--hackernewt-colors-mauve-900) 1px 1px 2px"
          >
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

const CommentWrapper: FC<{ children: ReactNode } & BoxProps> = ({
  children,
  ...props
}) => {
  return (
    <Box
      marginBlock="1rem"
      w="100%"
      display="inline-block"
      rounded="lg"
      {...props}
    >
      {children}
    </Box>
  );
};

export const UserComment: FC<{ commentId: number }> = memo(({ commentId }) => {
  const { comment, loading, error } = useComment(commentId);

  return (
    <DataLoader
      error={error}
      isLoading={loading}
      onLoading={<>...</>}
      onError={<>error</>}
      filter={
        comment
          ? [
              (comment) => comment.dead,
              (comment) => comment.deleted,
              (comment) => /\[flagged\]/gi.test(comment.text!),
            ]
          : []
      }
      data={comment}
    >
      <CommentWrapper>
        <HStack alignItems="stretch" h="100%" w="100%" rounded="lg" spacing={2}>
          <VStack position="relative">
            <VStack position="sticky" top="5rem" zIndex={5} rounded="full">
              <UserAvatarLink username={comment?.by!} size="sm" />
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

            <MarkdownText textId={comment?.id.toString()!} fontSize="sm">
              {comment?.text!}
            </MarkdownText>
          </VStack>
        </HStack>
      </CommentWrapper>
    </DataLoader>
  );
});

export const AskComment: FC<{ commentId: number }> = ({ commentId }) => {
  const { comment, loading, error } = useComment(commentId);

  return (
    <DataLoader
      error={error}
      isLoading={loading}
      onLoading={<>...</>}
      onError={<>error</>}
      data={comment}
    >
      <CommentWrapper>
        <AnsweredByUser username={comment?.by!} time={comment?.time!} />

        <Box>
          <MarkdownText
            textId={comment?.id.toString()!}
            fontSize="smaller"
            color="mauveDark.800"
            textIndent={0}
            indicator={false}
            marginBlockEnd="1rem"
          >
            {comment?.text!}
          </MarkdownText>
        </Box>
      </CommentWrapper>
    </DataLoader>
  );
};
