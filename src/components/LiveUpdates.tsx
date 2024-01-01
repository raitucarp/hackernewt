"use client";

import { useLiveUpdates } from "@/hooks/use-live";
import {
  AvatarGroup,
  Badge,
  Divider,
  HStack,
  Text,
  VStack,
} from "@chakra-ui/react";
import { UserAvatar } from "./UserAvatar";
import { FC } from "react";
import { useItem, useStory } from "@/hooks/use-item";
import { MarkdownText } from "./MarkdownText";
import { timeAgo } from "@/utils/time";

const LiveStory: FC<{ itemId: number }> = ({ itemId }) => {
  const { data, error } = useItem(itemId);
  if (data?.type === "comment") {
    return (
      <HStack
        alignItems="start"
        w="100%"
        position="relative"
        px={3}
        spacing={3}
      >
        <VStack alignItems="center" h="100%">
          <VStack
            w="100%"
            position="sticky"
            top="0"
            justify="center"
            py={3}
            zIndex={15}
            bg="mauve.900"
          >
            <UserAvatar username={data?.by} size="xs" />
          </VStack>
          <Divider orientation="vertical" borderColor="sage.800" />
        </VStack>
        <VStack
          alignItems="start"
          justify="start"
          sx={{
            "& blockquote": {
              p: 0,
              marginBlock: "0.5rem",
              "& p": { marginBlock: 0 },
            },
            "& .footnotes": { p: 0 },
            "& p": { fontSize: "xs", marginBlock: "0.1rem" },
          }}
          w="100%"
        >
          <VStack
            w="100%"
            position="sticky"
            top="0"
            spacing={0}
            alignItems="start"
            bg="mauve.900"
            zIndex={15}
            py={2}
          >
            <Text fontSize="sm" color="sage.400" fontWeight="700" as="span">
              {data.by}
            </Text>
            <Text fontSize="xs" color="sage.500" as="span">
              {timeAgo(data.time)}
            </Text>
          </VStack>
          <MarkdownText textId={data.id.toString()!}>{data.text}</MarkdownText>
        </VStack>
      </HStack>
    );
  }
  return <div>{data?.type}</div>;
};

export const ItemUpdates = () => {
  const { data, error } = useLiveUpdates("items");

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
      {data &&
        data?.length > 0 &&
        data?.map((itemId) => (
          <LiveStory key={itemId} itemId={itemId as number} />
        ))}
    </VStack>
  );
};

export const ProfileUpdates = () => {
  const { data, error } = useLiveUpdates("profiles");

  return (
    <VStack
      w="100%"
      p={4}
      pt={5}
      position="relative"
      alignItems="start"
      bgGradient="linear(to-br, sage.900, slate.900)"
    >
      <Badge top="0" right="0" position="absolute" colorScheme="blue">
        Profile Updates
      </Badge>
      <AvatarGroup max={10} size="sm">
        {data?.map((username) => (
          <UserAvatar username={username as string} key={username} />
        ))}
      </AvatarGroup>
    </VStack>
  );
};
