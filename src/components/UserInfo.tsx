"use client";

import { useAboutUser } from "@/hooks/use-user";
import { timeAgo } from "@/utils/time";
import {
  VStack,
  HStack,
  Tag,
  TagLeftIcon,
  TagLabel,
  Text,
  StackDivider,
} from "@chakra-ui/react";
import { FC } from "react";
import { FaRegSmile, FaCommentDots } from "react-icons/fa";
import { DataLoader } from "./DataLoader";
import { UserAvatar } from "./UserAvatar";
import humanFormat from "human-format";

export const AnsweredByUser: FC<{
  username: string;
  time: number;
  commentId: number;
}> = ({ username, time, commentId }) => {
  const { user, loading, error } = useAboutUser(username);

  return (
    <VStack
      alignItems="start"
      spacing={1}
      w="100%"
      p={1}
      position="sticky"
      top="5rem"
      bgColor="mauve.900"
      zIndex={34}
      py={2}
      borderBottom="1px solid"
      borderColor="mauveDark.200"
    >
      <HStack w="100%" justify="space-between">
        <Text as="span" fontSize="xs" color="mauveDark.800">
          answered {timeAgo(time)}
        </Text>
        <Text as="span" fontSize="xs" color="sky.700">
          #{commentId}
        </Text>
      </HStack>
      <HStack w="100%" fontSize="sm" justify="space-between">
        <DataLoader<typeof user>
          error={error}
          isLoading={loading}
          data={user}
          onLoading={
            <HStack>
              <UserAvatar username={username} size="xs" />
              <VStack spacing={0} alignItems="start">
                <Text as="span" fontWeight="bold">
                  {user?.id}
                </Text>
              </VStack>
            </HStack>
          }
          onError={<>...</>}
        >
          <HStack>
            <UserAvatar username={username} size="xs" />
            <VStack spacing={0} alignItems="start">
              <Text as="span" fontWeight="bold">
                {user?.id}
              </Text>
              {user?.created && (
                <Text as="span" color="mauve.400" fontSize="xs">
                  joined {timeAgo(user?.created!)}
                </Text>
              )}
            </VStack>
          </HStack>
          <HStack>
            {user?.karma && (
              <Tag size="sm" colorScheme="sky">
                <TagLeftIcon as={FaRegSmile} />
                <TagLabel>
                  {humanFormat(user?.karma, { maxDecimals: 1 })}
                </TagLabel>
              </Tag>
            )}
            {user?.submitted && (
              <Tag size="sm" colorScheme="green">
                <TagLeftIcon as={FaCommentDots} />
                <TagLabel>
                  {humanFormat(user?.submitted.length, { maxDecimals: 1 })}
                </TagLabel>
              </Tag>
            )}
          </HStack>
        </DataLoader>
      </HStack>
    </VStack>
  );
};

export const AskedByUserInfo: FC<{ username: string }> = ({ username }) => {
  const { user, loading, error } = useAboutUser(username);
  return (
    <VStack
      bgColor="mauveDark.200"
      p={3}
      rounded="lg"
      w="max-content"
      alignItems="start"
      _hover={{ bgColor: "mauveDark.300" }}
    >
      <DataLoader<typeof user>
        error={error}
        isLoading={loading}
        data={user}
        onLoading={
          <HStack w="100%">
            <UserAvatar username={username} size="sm" />
            <VStack alignItems="start" spacing={0}>
              <Text as="span" fontSize="sm" fontWeight="bold">
                {username}
              </Text>
              <Text as="span" fontSize="xs">
                ...
              </Text>
            </VStack>
          </HStack>
        }
        onError={<>...</>}
      >
        <HStack w="100%">
          <UserAvatar username={username} size="sm" />
          <VStack alignItems="start" flex={1}>
            <VStack alignItems="start" spacing={0}>
              <Text as="span" fontSize="sm" fontWeight="bold">
                {username}
              </Text>
              {user?.created && (
                <Text as="span" fontSize="xs">
                  joined {timeAgo(user?.created)}
                </Text>
              )}
            </VStack>
          </VStack>
        </HStack>
        <HStack w="100%">
          {user?.karma && (
            <Tag size="sm" colorScheme="sky">
              <TagLeftIcon as={FaRegSmile} />
              <TagLabel>
                {humanFormat(user?.karma, { maxDecimals: 2 })} karma
              </TagLabel>
            </Tag>
          )}
          {user?.submitted && (
            <Tag size="sm" colorScheme="green">
              <TagLeftIcon as={FaCommentDots} />
              <TagLabel>
                {humanFormat(user?.submitted.length, { maxDecimals: 2 })}{" "}
                submitted
              </TagLabel>
            </Tag>
          )}
        </HStack>
      </DataLoader>
    </VStack>
  );
};
