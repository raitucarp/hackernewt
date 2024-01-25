"use client";

import { useLiveItems, useUpdatedProfiles } from "@/hooks/use-live";
import {
  AvatarGroup,
  Badge,
  Button,
  Divider,
  HStack,
  Heading,
  Text,
  VStack,
} from "@chakra-ui/react";
import { UserAvatarLink } from "./UserAvatar";
import { FC, ReactNode, memo, useEffect, useState, useTransition } from "react";
import { Comment, Item, Story, useItem } from "@/hooks/use-item";
import { MarkdownText } from "./MarkdownText";
import { timeAgo } from "@/utils/time";
import { range, uniq } from "lodash";
import { FaEye } from "react-icons/fa";
import { DataLoader } from "./DataLoader";
import { match } from "ts-pattern";
import { CommentSkeleton } from "./Loader/CommentSkeleton";
import { ProfileUpdateSkeleton } from "./Loader/LiveUpdateSkeleton";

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

const LiveUpdateHeader: FC<
  Pick<Story, "id" | "by" | "time"> & { parent?: number }
> = ({ by, id, time, parent }) => {
  return (
    <VStack
      w="100%"
      position="sticky"
      top="1rem"
      spacing={1}
      alignItems="start"
      bg="mauve.900"
      zIndex={15}
      py={2}
      justify="space-between"
      borderBottom="1px solid"
      borderColor="mauveDarkA.200"
    >
      <HStack
        // divider={<Text as="span">.</Text>}
        spacing={2}
        w="100%"
        justify="start"
      >
        <Text fontSize="sm" color="sage.400" fontWeight="700" as="span">
          {by}
        </Text>
        <Text fontSize="xs" color="sage.500" as="span">
          {timeAgo(time)}
        </Text>
      </HStack>
      <HStack justify="center" zIndex={35} spacing={1}>
        <Badge colorScheme="sky">#{id}</Badge>
        {parent && (
          <>
            <Text as="span" fontSize="xs">
              in reply to
            </Text>
            <Badge colorScheme="mauve">#{parent}</Badge>
          </>
        )}
      </HStack>
    </VStack>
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
        ".footnotes": {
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
      top="1.2rem"
      justify="center"
      py={3}
      zIndex={15}
      bg="mauve.900"
    >
      <UserAvatarLink username={username} size="xs" />
    </VStack>
  );
};

const LiveComment: FC<Comment> = memo(
  ({ by, id, kids, parent, text, time }) => {
    return (
      <LiveUpdateItemWrapper>
        <VStack alignItems="center" h="100%">
          <LiveUpdateStickyAvatar username={by} />
          <Divider orientation="vertical" borderColor="sage.800" />
        </VStack>
        <LiveUpdateRight>
          <LiveUpdateHeader by={by} id={id} time={time} parent={parent} />
          <MarkdownText textId={id.toString()!}>{text!}</MarkdownText>
        </LiveUpdateRight>
      </LiveUpdateItemWrapper>
    );
  }
);

const LiveUserStory: FC<Story> = memo(
  ({ by, descendants, id, kids, score, time, title, url }) => {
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
  }
);

const LiveStory: FC<{ itemId: number }> = memo(({ itemId }) => {
  const { item, loading, error } = useItem(itemId);

  return (
    <DataLoader<typeof item>
      isLoading={loading}
      error={error}
      onError={<>error</>}
      onLoading={<CommentSkeleton />}
      filter={[(item) => item!.dead, (item) => item!.deleted]}
      data={item}
    >
      {match(item?.type)
        .with("story", () => <LiveUserStory {...(item! as Story)} />)
        .with("comment", () => <LiveComment {...(item! as Comment)} />)
        .otherwise(() => null)}
    </DataLoader>
  );
});

export const ItemUpdates = memo(() => {
  const { items, loading, error } = useLiveItems();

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
      // pt={5}
    >
      <HStack
        position="sticky"
        top="0"
        zIndex={35}
        bgColor="mauve.900"
        w="100%"
        // py={3}
        borderBottom="1px"
        borderColor="mauveDark.100"
        alignItems="center"
        justify="space-between"
        backdropFilter="blur(1px)"
      >
        <Badge colorScheme="green">
          {!items ? "" : items.length} live updates
        </Badge>
        <Button size="xs" variant="ghost" rightIcon={<FaEye />}>
          watch
        </Button>
      </HStack>
      <DataLoader
        onLoading={range(0, 10)
          .fill(0)
          .map((__, index) => (
            <CommentSkeleton key={`live-${index}`} />
          ))}
        onError={<>error</>}
        isLoading={loading}
        error={error}
        data={items}
      >
        {uniq(items).map((itemId, index) => (
          <LiveStory key={`live-${itemId}`} itemId={itemId} />
        ))}
      </DataLoader>
    </VStack>
  );
});

export const ProfileUpdates = () => {
  const { profiles, error, loading } = useUpdatedProfiles();

  return (
    <VStack
      w="100%"
      py={3}
      pt={8}
      position="relative"
      alignItems="center"
      bgGradient="linear(to-br, sage.900, slate.900)"
      spacing={2}
      overflow="hidden"
    >
      <HStack
        position="absolute"
        top="0"
        w="100%"
        // py={3}

        alignItems="center"
        justify="space-between"
        backdropFilter="blur(1px)"
      >
        <Badge colorScheme="blue">{profiles?.length} Profile Updates</Badge>
        <Button size="xs" variant="ghost" rightIcon={<FaEye />}>
          watch
        </Button>
      </HStack>
      <DataLoader
        onLoading={<ProfileUpdateSkeleton />}
        onError={<>error</>}
        isLoading={loading}
        error={error}
        data={profiles}
      >
        <AvatarGroup max={10} size="sm">
          {profiles?.map((username) => (
            <UserAvatarLink username={username} key={`profiles-${username}`} />
          ))}
        </AvatarGroup>
      </DataLoader>
    </VStack>
  );
};
