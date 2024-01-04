"use client";

import { useLiveItems, useUpdatedProfiles } from "@/hooks/use-live";
import {
  AvatarGroup,
  Badge,
  Divider,
  HStack,
  Heading,
  Text,
  VStack,
} from "@chakra-ui/react";
import { UserAvatar } from "./UserAvatar";
import { FC, ReactNode } from "react";
import { Comment, Story, useItem } from "@/hooks/use-item";
import { MarkdownText } from "./MarkdownText";
import { timeAgo } from "@/utils/time";

const LiveUpdateItemWrapper: FC<{ children: ReactNode }> = ({ children }) => {
  return (
    <HStack
      alignItems="start"
      w="100%"
      position="relative"
      px={3}
      pr={0}
      spacing={3}
    >
      {children}
    </HStack>
  );
};

const LiveUpdateHeader: FC<Pick<Story, "id" | "by" | "time">> = ({
  by,
  id,
  time,
}) => {
  return (
    <HStack
      w="100%"
      position="sticky"
      top="0"
      spacing={0}
      alignItems="center"
      bg="mauve.900"
      zIndex={15}
      py={2}
      justify="space-between"
      borderBottom="1px solid"
      borderColor="mauveDarkA.200"
    >
      <VStack flex={1} spacing={0} alignItems="start">
        <Text fontSize="sm" color="sage.400" fontWeight="700" as="span">
          {by}
        </Text>
        <Text fontSize="xs" color="sage.500" as="span">
          {timeAgo(time)}
        </Text>
      </VStack>
      <Badge colorScheme="sky" zIndex={35}>
        #{id}
      </Badge>
    </HStack>
  );
};

const LiveUpdateRight: FC<{ children: ReactNode }> = ({ children }) => {
  return (
    <VStack
      alignItems="start"
      justify="start"
      sx={{
        "& blockquote": {
          p: 0,
          margin: 0,
          marginBlock: 0,
          "& p": { marginBlock: 0 },
        },
        "& .footnotes": {
          p: 0,
          "& li": { margin: 0 },
          "& ol, & ul": { padding: 0, margin: 0 },
        },
        "& p": { fontSize: "xs", marginBlock: "0.1rem" },
        "& li": { fontSize: "xs", margin: 0, "& p": { textIndent: 0 } },
      }}
      w="100%"
    >
      {children}
    </VStack>
  );
};

const LiveUpdateStickyAvatar: FC<{ username: string }> = ({ username }) => {
  return (
    <VStack
      w="100%"
      position="sticky"
      top="0"
      justify="center"
      py={3}
      zIndex={15}
      bg="mauve.900"
    >
      <UserAvatar username={username} size="xs" />
    </VStack>
  );
};

const LiveComment: FC<Comment> = ({ by, id, kids, parent, text, time }) => {
  return (
    <LiveUpdateItemWrapper>
      <VStack alignItems="center" h="100%">
        <LiveUpdateStickyAvatar username={by} />
        <Divider orientation="vertical" borderColor="sage.800" />
      </VStack>
      <LiveUpdateRight>
        <LiveUpdateHeader by={by} id={id} time={time} />
        <MarkdownText textId={id.toString()!}>{text!}</MarkdownText>
      </LiveUpdateRight>
    </LiveUpdateItemWrapper>
  );
};

const LiveUserStory: FC<Story> = ({
  by,
  descendants,
  id,
  kids,
  score,
  time,
  title,
  url,
}) => {
  return (
    <LiveUpdateItemWrapper>
      <VStack alignItems="center" h="100%">
        <LiveUpdateStickyAvatar username={by} />
        <Divider orientation="vertical" borderColor="sage.800" />
      </VStack>
      <LiveUpdateRight>
        <LiveUpdateHeader by={by} id={id} time={time} />
        <Heading fontSize="md" fontWeight="400">
          {title}
        </Heading>
      </LiveUpdateRight>
    </LiveUpdateItemWrapper>
  );
};

const LiveStory: FC<{ itemId: number }> = ({ itemId }) => {
  const { item, loading, error } = useItem(itemId);
  if (!item || loading) return null;

  const { dead, deleted, type } = item;
  if (dead || deleted) return null;
  if (type === "comment") {
    return <LiveComment {...item} />;
  }

  return <LiveUserStory {...item} />;
};

export const ItemUpdates = () => {
  const { items, loading, error } = useLiveItems();

  if (loading || !items) return null;

  return (
    <VStack
      overflow="hidden"
      overflowY="scroll"
      position="relative"
      w="100%"
      flex={1}
      whiteSpace="break-spaces"
      wordBreak="break-word"
      alignItems="start"
      justify="start"
    >
      <Badge
        top="0"
        left="100%"
        position="sticky"
        colorScheme="green"
        zIndex={35}
      >
        Story Updates
      </Badge>
      {items.map((itemId) => (
        <LiveStory key={itemId} itemId={itemId} />
      ))}
    </VStack>
  );
};

export const ProfileUpdates = () => {
  const { profiles, error, loading } = useUpdatedProfiles();

  if (loading || !profiles) return null;

  return (
    <VStack
      w="100%"
      p={4}
      pt={5}
      position="relative"
      alignItems="center"
      bgGradient="linear(to-br, sage.900, slate.900)"
    >
      <Badge top="0" right="0" position="absolute" colorScheme="blue">
        Profile Updates
      </Badge>
      <AvatarGroup max={10} size="sm">
        {profiles.map((username) => (
          <UserAvatar username={username} key={username} />
        ))}
      </AvatarGroup>
    </VStack>
  );
};
