"use client";

import { Story } from "@/hooks/use-item";
import {
  Avatar,
  Box,
  Button,
  HStack,
  Heading,
  IconButton,
  Image,
  Spinner,
  StackDivider,
  Tag,
  TagLabel,
  TagLeftIcon,
  Text,
  VStack,
} from "@chakra-ui/react";
import { FC } from "react";
import { FaArrowCircleUp, FaArrowUp, FaCaretUp, FaGlobe } from "react-icons/fa";
import useSWR from "swr";
import { DataLoader } from "../DataLoader";
import { timeAgo } from "@/utils/time";
import { UserAvatar } from "../UserAvatar";
import { ShowHNComment } from "../Comment";
import { FiExternalLink } from "react-icons/fi";
import { ShowHNCommentWrapper } from "../Wrapper";

export const ShowStory: FC<Story> = ({
  by,
  dead,
  deleted,
  descendants,
  id,
  kids,
  score,
  time,
  title,
  type,
  text,
  url,
}) => {
  const { data, error, isLoading } = useSWR(
    url,
    ($url: string) => {
      const _url = "/api/meta?url=" + $url;
      return fetch(_url).then((v) => v.json());
    },
    {}
  );
  const $title = title.replace(/Show HN/gi, "").replace(/^\:/gi, "");
  return (
    <VStack
      w="85%"
      mx="auto"
      // bg="mauveDarkA.25"
      bgGradient="linear(to-br, mauveDarkA.25, mauveDarkA.50)"
      rounded="lg"
      border="1px solid"
      borderColor="mauveDarkA.50"
      overflow="hidden"
      spacing={1}
      divider={<StackDivider borderColor="mauveDarkA.50" />}
    >
      <HStack w="100%" justify="space-between" spacing={3} p={2} px={4}>
        <DataLoader
          isLoading={isLoading}
          error={error}
          onError={null}
          onLoading={<Spinner size="lg" />}
          data={data}
        >
          {data && <Avatar src={data.logo} w="3rem" bgColor="mauveDark.100" />}
        </DataLoader>
        <VStack alignItems="start" flex={1} spacing={0}>
          <Text as="span" color="mauveDark.800" fontSize="xs">
            {timeAgo(time)}
          </Text>

          <Heading fontSize="md" w="90%">
            {$title}
            <IconButton
              aria-label="visit site"
              size="xs"
              variant="ghost"
              isRound
              icon={<FiExternalLink />}
              as="a"
              href={url}
              target="_blank"
            />
          </Heading>

          <HStack>
            <HStack>
              <Text as="span" color="mauveDark.800" fontSize="sm">
                by
              </Text>
              <HStack spacing={1}>
                <UserAvatar username={by} size="2xs" />
                <Text
                  as="span"
                  color="mauve.400"
                  fontSize="sm"
                  fontWeight="600"
                >
                  {by}
                </Text>
              </HStack>
            </HStack>
            {url && (
              <Tag
                colorScheme="jade"
                as="a"
                href={"://" + new URL(url).host.replace(/^w{2,}\./, "")}
              >
                <TagLeftIcon as={FaGlobe} />
                <TagLabel>{new URL(url).host.replace(/^w{2,}\./, "")}</TagLabel>
              </Tag>
            )}
          </HStack>
        </VStack>

        <VStack w="3rem" alignItems="center">
          <Button
            variant="ghost"
            colorScheme="orange"
            display="flex"
            flexDir="column"
            justifyContent="center"
            alignItems="center"
            w="100%"
            size="lg"
          >
            <FaCaretUp />
            {score}
          </Button>
        </VStack>
      </HStack>
      {kids && kids.length > 0 && (
        <ShowHNCommentWrapper useNavigation={kids.length > 3}>
          {kids.map((commentId) => (
            <ShowHNComment commentId={commentId} key={commentId} />
          ))}
        </ShowHNCommentWrapper>
      )}
    </VStack>
  );
};
