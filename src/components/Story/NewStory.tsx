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
  HStack,
  Heading,
  Image,
  Link,
  LinkBox,
  LinkOverlay,
  StackDivider,
  Tag,
  TagLabel,
  TagLeftIcon,
  TagRightIcon,
  Text,
  VStack,
} from "@chakra-ui/react";
import { FC, memo } from "react";
import { MarkdownText } from "../MarkdownText";
import { UserAvatar } from "../UserAvatar";
import useSWR from "swr";
import { DataLoader } from "../DataLoader";
import { useAboutUser } from "@/hooks/use-user";
import {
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

export const NewStoryUrlPreview: FC<{ url: string }> = ({ url }) => {
  const { data, error, isLoading } = useSWR(url, ($url: string) => {
    const _url = "/api/meta?url=" + $url;
    return fetch(_url).then((v) => v.json());
  });

  return (
    <DataLoader
      onLoading={<>...</>}
      onError={<Button>reload</Button>}
      isLoading={isLoading}
      error={error}
      data={data}
    >
      <LinkBox
        as={VStack}
        alignItems={"start"}
        border="1px solid"
        borderColor="mauveDark.100"
        bgGradient="linear(to-br, mauveDarkA.50, skyDarkA.0)"
        p={3}
        rounded="lg"
        w="100%"
        minH="5rem"
        justify="center"
        transition="0.4s all ease-in-out"
        _hover={{
          bgGradient: "linear(to-br, mauveDarkA.100, skyDarkA.25)",
        }}
        role="group"
      >
        {data?.title && (
          <Heading
            fontSize="xl"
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

        <LinkOverlay
          href={url}
          target="_blank"
          color="blue.500"
          fontSize="lg"
          fontWeight="bold"
          textDecor="underline"
          textDecorationColor="sky.500"
          textDecorationThickness="0.1rem"
          _hover={{
            color: "blue.400",
            textDecorationStyle: "double",
            textDecorationColor: "blue.400",
          }}
        >
          {url}
        </LinkOverlay>

        {data?.description && (
          <Text
            fontSize="xs"
            color="mauve.400"
            textAlign="left"
            _groupHover={{ color: "mauve.200" }}
          >
            {data?.description}
          </Text>
        )}
      </LinkBox>
    </DataLoader>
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
        <HStack py={2}>
          <UserAvatar username={username} size="xs" />
          <Text as="span" fontSize="sm" color="mauve.400" fontWeight="bold">
            {username}
          </Text>
        </HStack>
      }
    >
      <HStack py={2} width="100%" justify="space-between">
        <HStack divider={<StackDivider />} flex={1}>
          <HStack>
            <UserAvatar username={user?.id!} size="xs" />
            <Text as="span" fontSize="sm" color="mauve.400" fontWeight="bold">
              {user?.id!}
            </Text>
          </HStack>
          <Text as="span" fontSize="sm" color="mauve.500">
            joined {timeAgo(user?.created!, { addSuffix: false })}
          </Text>
        </HStack>
        <HStack>
          {user?.karma && (
            <Tag
              size="md"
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
              size="md"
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
  const isShowHN = story.title.match(/^Show HN/gi) ? true : false;
  const isAskHN = story.title.match(/^Ask HN/gi) ? true : false;

  const title = story.title
    .replace(/^Show HN/gi, "")
    .replace(/^Ask HN/gi, "")
    .replace(/^\:/gi, "");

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
          py={3}
          px={5}
          position="sticky"
          top="-1"
          bgColor="mauveDarkA.50"
          bgGradient="linear(to-br, mauveDark.50, mauveA.800)"
          zIndex={30}
          as={VStack}
          spacing={1}
          alignItems="start"
        >
          <NewStoryBy username={story.by} />
          <Heading fontSize="2xl">{title}</Heading>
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
        <CardBody p={5} as={VStack} spacing={3} alignItems="start">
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
