"use client";

import { Story } from "@/hooks/use-item";
import { timeAgo } from "@/utils/time";
import {
  AspectRatio,
  Box,
  Button,
  Card,
  CardBody,
  CardFooter,
  CardHeader,
  Collapse,
  HStack,
  Heading,
  IconButton,
  Image,
  Link,
  LinkBox,
  LinkOverlay,
  Spinner,
  StackDivider,
  Tag,
  TagLabel,
  TagLeftIcon,
  TagRightIcon,
  Text,
  VStack,
  useDisclosure,
} from "@chakra-ui/react";
import { FC, memo, useState } from "react";
import { MarkdownText } from "../MarkdownText";
import { UserAvatar } from "../UserAvatar";
import useSWR from "swr";
import { DataLoader } from "../DataLoader";
import { useAboutUser } from "@/hooks/use-user";
import {
  FaArrowRight,
  FaClock,
  FaCommentDots,
  FaGlobe,
  FaMobile,
  FaQuestion,
  FaSmile,
} from "react-icons/fa";
import humanFormat from "human-format";
import { match } from "ts-pattern";

const YoutubeWithAspectRatio: FC<{ url: string }> = ({ url }) => {
  const $url = new URL(url);
  const id = $url.searchParams.get("v")!;
  const list = $url.searchParams.get("list");
  const isPlaylist = $url.pathname === "/playlist";

  const embedUrl = isPlaylist ? `?listType=playlist&list=${list}` : `/${id}`;

  return (
    <AspectRatio w="100%" ratio={16 / 9}>
      <iframe
        src={`https://www.youtube.com/embed${embedUrl}`}
        frameBorder="0"
        allow="accelerometer; autoplay; encrypted-media; gyroscope; picture-in-picture"
        allowFullScreen
      />
    </AspectRatio>
  );
};

const GeneralUrlPreview: FC<{ url: string }> = ({ url }) => {
  return match(url)
    .when(
      (url) => {
        const $url = new URL(url);
        return $url.host.match(/youtube.com/gi);
      },
      (url) => <YoutubeWithAspectRatio url={url} />
    )
    .otherwise(() => <NewStoryUrlPreview url={url} />);
};

const UrlPreviewDescription: FC<{ children: string }> = ({ children }) => {
  const { isOpen, onToggle } = useDisclosure({ defaultIsOpen: false });

  const handleToggle = (evt: any) => {
    evt.stopPropagation();
    onToggle();
  };

  return (
    <>
      <Collapse startingHeight={"5rem"} in={isOpen}>
        <Text
          fontSize="xs"
          color="mauve.400"
          textAlign="left"
          _groupHover={{ color: "mauve.200" }}
          onClick={handleToggle}
        >
          {children}
        </Text>
      </Collapse>
    </>
  );
};

const UrlPreviewUrl: FC<{ children: string }> = ({ children }) => {
  const $url = new URL(children);
  return (
    <HStack
      bgColor="mauveA.400"
      pl={4}
      pr={1}
      py={1}
      rounded="full"
      w="100%"
      justify="space-between"
      border="1px solid"
      borderColor="mauveDarkA.100"
    >
      <LinkOverlay
        noOfLines={1}
        href={children}
        target="_blank"
        // color="blue.500"
        m={1}
        fontSize="sm"
        _hover={{
          color: "blue.400",
          textDecorationStyle: "double",
          textDecorationColor: "blue.400",
        }}
      >
        {children
          .replaceAll($url.protocol, "")
          .replace(/^\/{2,}/gi, "")
          .replace(/^w{2,}\./gi, "")
          .replace(/\/$/gi, "")}
      </LinkOverlay>
      <IconButton
        aria-label={`go to ${children}`}
        isRound
        size="sm"
        colorScheme="sageDark"
        icon={<FaArrowRight />}
      />
    </HStack>
  );
};

export const NewStoryUrlPreview: FC<{ url: string }> = ({ url }) => {
  const { data, error, isLoading } = useSWR(url, ($url: string) => {
    const _url = "/api/meta?url=" + $url;
    return fetch(_url).then((v) => v.json());
  });

  return (
    <LinkBox
      as={VStack}
      alignItems={"start"}
      border="1px solid"
      borderColor="mauveDark.100"
      bgGradient="linear(to-br, mauveDarkA.50, skyDarkA.0)"
      p={0}
      rounded="3xl"
      overflow="hidden"
      w="100%"
      justify="center"
      transition="0.4s all ease-in-out"
      _hover={{
        bgGradient: "linear(to-br, mauveDarkA.100, skyDarkA.25)",
      }}
      role="group"
      spacing={0}
    >
      <DataLoader
        onLoading={
          <>
            <UrlPreviewUrl>{url}</UrlPreviewUrl>
            <VStack w="100%" alignItems="center" minH="10rem" justify="center">
              <Spinner color="mauve.800" size="sm" />
            </VStack>
          </>
        }
        onError={<Button>reload</Button>}
        isLoading={isLoading}
        error={error}
        data={data}
      >
        {data?.url && <UrlPreviewUrl>{data?.url}</UrlPreviewUrl>}
        {(data?.title !== "" ||
          data?.image !== "" ||
          data?.description !== "") && (
          <VStack
            w="100%"
            p={2}
            bgColor="mauveA.400"
            alignItems="start"
            rounded="lg"
          >
            {data?.title && (
              <Heading
                fontSize="md"
                noOfLines={3}
                fontWeight="400"
                color="mauve.200"
                _groupHover={{ color: "mauve.100" }}
              >
                {data.title}
              </Heading>
            )}
            {data?.image && (
              <AspectRatio maxW="100%" minW="100%" ratio={16 / 9}>
                <Image
                  objectFit="cover"
                  src={data?.image}
                  alt={data?.title}
                  rounded="md"
                />
              </AspectRatio>
            )}

            {data?.description && (
              <UrlPreviewDescription>{data?.description}</UrlPreviewDescription>
            )}
          </VStack>
        )}
      </DataLoader>
    </LinkBox>
  );
};

const UrlDomainTag: FC<{ url: string }> = ({ url }) => {
  const $url = new URL(url);
  return (
    <Tag size="md" borderRadius="full" variant="subtle" colorScheme="jade">
      <TagLeftIcon as={FaGlobe} />
      <TagLabel as="a" href={$url.protocol + $url.host} target="_blank">
        {$url.host.replace(/^www\./gi, "")}
      </TagLabel>
    </Tag>
  );
};

const NewStoryBy: FC<{ username: string }> = memo(({ username }) => {
  const { user, loading, error } = useAboutUser(username);
  return (
    <DataLoader
      isLoading={loading}
      error={error}
      onError={<>error</>}
      data={user}
      onLoading={
        <HStack>
          <UserAvatar username={username} size="xs" />
          <Text as="span" fontSize="sm" color="mauve.400" fontWeight="bold">
            {username}
          </Text>
        </HStack>
      }
    >
      <HStack width="100%" justify="space-between">
        <HStack flex={1}>
          <UserAvatar username={user?.id!} size="sm" />
          <VStack alignItems={"start"} spacing={0}>
            <Text as="span" fontSize="sm" color="mauve.400" fontWeight="bold">
              {user?.id!}
            </Text>
            <Text as="span" fontSize="xs" color="mauve.500">
              joined {timeAgo(user?.created!, { addSuffix: false })}
            </Text>
          </VStack>
        </HStack>
        <HStack>
          {user?.karma && (
            <Tag
              size="sm"
              borderRadius="full"
              variant="subtle"
              colorScheme="jade"
            >
              <TagLeftIcon as={FaSmile} />
              <TagLabel>
                {humanFormat(user?.karma, { maxDecimals: 1, separator: "" })}
              </TagLabel>
            </Tag>
          )}
          {user?.submitted && (
            <Tag
              size="sm"
              borderRadius="full"
              variant="subtle"
              colorScheme="blue"
            >
              <TagLeftIcon as={FaCommentDots} />
              <TagLabel>
                {humanFormat(user?.submitted.length, {
                  maxDecimals: 1,
                  separator: "",
                })}
              </TagLabel>
            </Tag>
          )}
        </HStack>
      </HStack>
    </DataLoader>
  );
});

export const NewStory: FC<Story> = memo((story) => {
  const isShowHN =
    story.title && story.title.match(/^Show HN/gi) ? true : false;
  const isAskHN = story.title && story.title.match(/^Ask HN/gi) ? true : false;

  const title = story.title
    ? story.title
        .replace(/^Show HN/gi, "")
        .replace(/^Ask HN/gi, "")
        .replace(/^\:/gi, "")
    : "";

  return (
    <Box
      display="inline-block"
      w="100%"
      wordBreak="break-word"
      marginBlockEnd="1rem"
    >
      <Card
        bgColor="mauveDarkA.50"
        bgGradient="linear(to-br, mauveA.600, mauveA.700)"
        w="100%"
        size="sm"
        p={0}
        border="1px solid"
        borderColor="mauveDarkA.200"
        rounded="lg"
      >
        <CardHeader
          py={2}
          position="sticky"
          top="-1"
          bgColor="mauveDarkA.50"
          bgGradient="linear(to-br, mauveDark.50, mauveA.800)"
          zIndex={30}
          as={VStack}
          spacing={3}
          alignItems="start"
        >
          <NewStoryBy username={story.by} />
          <Heading fontSize="xl">{title}</Heading>
          <HStack>
            <Tag
              size="md"
              borderRadius="full"
              variant="subtle"
              colorScheme="gray"
            >
              <TagLeftIcon as={FaClock} />
              <TagLabel>{timeAgo(story.time)}</TagLabel>
            </Tag>
            {isShowHN && (
              <Tag
                size="md"
                borderRadius="full"
                variant="subtle"
                colorScheme="orange"
              >
                <TagLeftIcon as={FaMobile} />
                <TagLabel>Show HN</TagLabel>
              </Tag>
            )}
            {isAskHN && (
              <Tag
                size="md"
                borderRadius="full"
                variant="subtle"
                colorScheme="blue"
              >
                <TagLeftIcon as={FaQuestion} />
                <TagLabel>Ask HN</TagLabel>
              </Tag>
            )}
            {story.url && story.url !== "" && <UrlDomainTag url={story.url} />}
          </HStack>
        </CardHeader>
        <CardBody p={2} px={3} as={VStack} spacing={3} alignItems="start">
          {story.text && (
            <MarkdownText
              textId={story.id.toString()!}
              textIndent="unset"
              indicator={false}
              marginBlockEnd="unset"
              fontSize="sm"
            >
              {story.text}
            </MarkdownText>
          )}
          {story.url && <GeneralUrlPreview url={story.url} />}
        </CardBody>
        {story.kids && story.kids.length > 0 && (
          <CardFooter>{JSON.stringify(story.kids)}</CardFooter>
        )}
      </Card>
    </Box>
  );
});
