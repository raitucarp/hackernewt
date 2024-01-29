"use client";

import {
  Box,
  Card,
  CardBody,
  CardHeader,
  Divider,
  HStack,
  SkeletonCircle,
  SkeletonText,
  StackDivider,
  VStack,
} from "@chakra-ui/react";
import { fill, random, range } from "lodash";
import { FC, Fragment, memo } from "react";
import { CommentWrapper, StoryCommentWrapper } from "../Wrapper";
import { CommentSkeleton } from "./CommentSkeleton";
import { StoryKind } from "@/hooks/use-stories";
import { match } from "ts-pattern";

export const BasicStorySkeleton: FC = memo(() => {
  const usernameWidth = random(3, 5);
  const agoWidth = random(8, 10);
  const titleWidth = random(40, 60);
  const linkWidth = random(30, 60);
  const commentRangeStart = random(5, 8);
  const commentRangeEnd = random(10, 15);
  const commentRange = range(commentRangeStart, commentRangeEnd).fill(0);

  return (
    <HStack w="100%" p={3} alignItems="stretch" spacing={3}>
      <VStack position="relative" alignItems="center">
        <Box>
          <SkeletonCircle
            size="12"
            startColor="orangeDarkA.25"
            endColor="orangeDarkA.100"
          />
        </Box>
        <Divider
          orientation="vertical"
          borderWidth="1px solid"
          borderColor="mauveDark.400"
        />
      </VStack>
      <VStack
        flex={1}
        divider={<StackDivider borderColor="mauveDark.200" />}
        alignItems="start"
      >
        <HStack w="100%" justify="space-between" position="relative">
          <VStack alignItems="start" flex={1}>
            <HStack w="100%">
              <SkeletonText
                noOfLines={1}
                spacing="1"
                skeletonHeight="2"
                startColor="mauveDarkA.200"
                endColor="mauveDarkA.300"
                w={`${usernameWidth}rem`}
              />
              <SkeletonText
                noOfLines={1}
                spacing="1"
                skeletonHeight="2"
                startColor="mauveDarkA.50"
                endColor="mauveDarkA.100"
                w={`${agoWidth}rem`}
              />
            </HStack>
            <SkeletonText
              noOfLines={1}
              spacing="1"
              skeletonHeight="5"
              w={`${titleWidth}%`}
              startColor="sageDarkA.200"
              endColor="sageDarkA.300"
            />
            <SkeletonText
              noOfLines={1}
              spacing="1"
              skeletonHeight="2"
              startColor="greenDarkA.100"
              endColor="greenDarkA.300"
              w={`${linkWidth}%`}
            />
          </VStack>
          <SkeletonText
            noOfLines={1}
            spacing="1"
            skeletonHeight="4"
            w={`6rem`}
            position="absolute"
            top="0"
            right="0"
            startColor="blueA.200"
            endColor="blueA.300"
          />
        </HStack>
        <StoryCommentWrapper>
          {commentRange.map((v, index) => (
            <CommentSkeleton key={`comment-skeleton-${index}`} />
          ))}
        </StoryCommentWrapper>
      </VStack>
    </HStack>
  );
});

export const NewStorySkeleton: FC = () => {
  const usernameSkeletonWidth = random(3, 5);
  const joinedSkeletonWidth = random(5, 8);
  return (
    <Box
      display="inline-block"
      w="100%"
      wordBreak="break-word"
      marginBlock="0.2rem"
    >
      <Card
        bgColor="mauveA.600"
        bgGradient="linear(to-br, mauveA.50, mauveA.200)"
        w="100%"
        size="sm"
        p={0}
        border="1px solid"
        borderColor="mauveDarkA.100"
        overflow="hidden"
        rounded="lg"
      >
        <CardHeader
          py={3}
          position="sticky"
          top="-1"
          // bgColor="mauveA.50"
          bgGradient="linear(to-br, mauveA.200, mauveA.600)"
          zIndex={30}
          as={VStack}
          spacing={3}
          alignItems="start"
        >
          <HStack alignItems="start" w="100%" justify="space-between">
            <HStack>
              <SkeletonCircle
                size="9"
                startColor="orangeA.25"
                endColor="orangeA.50"
              />
              <VStack justify="start" alignItems="start">
                <SkeletonText
                  noOfLines={1}
                  spacing="1"
                  skeletonHeight="3"
                  w={`${usernameSkeletonWidth}rem`}
                  startColor="mauveDarkA.100"
                  endColor="mauveDarkA.200"
                />
                <SkeletonText
                  noOfLines={1}
                  spacing="1"
                  skeletonHeight="2"
                  w={`${joinedSkeletonWidth}rem`}
                  startColor="mauveDarkA.50"
                  endColor="mauveDarkA.100"
                />
              </VStack>
            </HStack>
            <HStack alignItems="center">
              <SkeletonText
                noOfLines={1}
                spacing="1"
                skeletonHeight="4"
                w={`4rem`}
                startColor="greenDarkA.50"
                endColor="greenDarkA.100"
              />
              <SkeletonText
                noOfLines={1}
                spacing="1"
                skeletonHeight="4"
                w={`4rem`}
                startColor="skyDarkA.50"
                endColor="skyDarkA.100"
              />
            </HStack>
          </HStack>
          <SkeletonText
            w="100%"
            noOfLines={2}
            spacing="1"
            skeletonHeight="1.5rem"
            startColor="mauveDarkA.100"
            endColor="mauveDarkA.200"
          />
          <HStack>
            <SkeletonText
              noOfLines={1}
              spacing="1"
              skeletonHeight="4"
              w={`6rem`}
              startColor="mauveDarkA.50"
              endColor="mauveDarkA.100"
              rounded="full"
            />
            <SkeletonText
              noOfLines={1}
              spacing="1"
              skeletonHeight="4"
              w={`7rem`}
              startColor="greenDarkA.50"
              endColor="greenDarkA.100"
              rounded="full"
            />
          </HStack>
        </CardHeader>
        <CardBody
          p={2}
          px={3}
          as={VStack}
          spacing={3}
          alignItems="start"
        ></CardBody>
      </Card>
    </Box>
  );
};

export const AskStorySkeleton: FC = memo(() => {
  const titleWidth = random(40, 50);
  const askedTimeWidth = random(8, 10);
  const votesWidth = () => random(4, 7);
  return (
    <VStack
      w="100%"
      p={2}
      px={5}
      border="1px solid"
      borderColor="mauveDark.100"
      alignItems="start"
      spacing={3}
      divider={<StackDivider borderColor="mauveDark.200" />}
    >
      <VStack alignItems="start">
        <SkeletonText
          noOfLines={1}
          spacing="1"
          skeletonHeight="2rem"
          w={`${titleWidth}rem`}
          startColor="mauveDarkA.50"
          endColor="mauveDarkA.100"
        />
        <HStack divider={<StackDivider borderColor="mauveDark.200" />}>
          <SkeletonText
            noOfLines={1}
            spacing="1"
            skeletonHeight="2"
            w={`${askedTimeWidth}rem`}
            startColor="mauveDarkA.25"
            endColor="mauveDarkA.50"
          />
          <SkeletonText
            noOfLines={1}
            spacing="1"
            skeletonHeight="2"
            w={`${votesWidth()}rem`}
            startColor="mauveDarkA.25"
            endColor="mauveDarkA.50"
          />
          <SkeletonText
            noOfLines={1}
            spacing="1"
            skeletonHeight="2"
            w={`${votesWidth()}rem`}
            startColor="mauveDarkA.25"
            endColor="mauveDarkA.50"
          />
          <SkeletonText
            noOfLines={1}
            spacing="1"
            skeletonHeight="2"
            w={`${votesWidth()}rem`}
            startColor="mauveDarkA.25"
            endColor="mauveDarkA.50"
          />
          <SkeletonText
            noOfLines={1}
            spacing="1"
            skeletonHeight="2"
            w={`${votesWidth()}rem`}
            startColor="purpleDarkA.25"
            endColor="purpleDarkA.50"
          />
        </HStack>
      </VStack>

      <HStack alignItems="start" w="100%">
        <VStack position="relative" height="100%" alignItems="center">
          <SkeletonCircle
            size="12"
            startColor="mauveDarkA.50"
            endColor="mauveDarkA.100"
          />
          <Divider
            flex={1}
            border="1px solid"
            borderColor="mauveDark.100"
            orientation="vertical"
          />
        </VStack>
        <VStack
          alignItems="start"
          justify="start"
          flex={1}
          spacing={"2rem"}
          position="relative"
          w="100%"
        >
          <Box w="100%">
            <HStack justify="end" float="right" ml="3rem">
              <VStack
                bgColor="mauveDarkA.25"
                p={3}
                rounded="lg"
                w="max-content"
                minW="13rem"
                alignItems="start"
              >
                <HStack>
                  <SkeletonCircle
                    size="8"
                    startColor="mauveDarkA.50"
                    endColor="mauveDarkA.100"
                  />
                  <VStack alignItems="start">
                    <SkeletonText
                      noOfLines={1}
                      spacing="1"
                      skeletonHeight="2"
                      w={`${votesWidth()}rem`}
                      startColor="mauveDarkA.50"
                      endColor="mauveDarkA.100"
                    />
                    <SkeletonText
                      noOfLines={1}
                      spacing="1"
                      skeletonHeight="2"
                      w={`${votesWidth()}rem`}
                      startColor="mauveDarkA.25"
                      endColor="mauveDarkA.50"
                    />
                  </VStack>
                </HStack>
                <HStack>
                  <SkeletonText
                    noOfLines={1}
                    spacing="1"
                    skeletonHeight="3"
                    w={`4rem`}
                    startColor="blueA.50"
                    endColor="blueA.100"
                  />
                  <SkeletonText
                    noOfLines={1}
                    spacing="1"
                    skeletonHeight="3"
                    w={`4rem`}
                    startColor="greenA.50"
                    endColor="greenA.100"
                  />
                </HStack>
              </VStack>
            </HStack>

            <SkeletonText
              noOfLines={5}
              spacing="2"
              skeletonHeight="3"
              w={`35rem`}
              startColor="mauveDark.100"
              endColor="mauveDarkA.200"
              mb={8}
            />
            <SkeletonText
              noOfLines={3}
              spacing="2"
              skeletonHeight="3"
              w={`30rem`}
              startColor="mauveDark.100"
              endColor="mauveDarkA.200"
              mb={8}
            />
            <SkeletonText
              noOfLines={3}
              spacing="2"
              skeletonHeight="3"
              w={`40rem`}
              startColor="mauveDark.100"
              endColor="mauveDarkA.200"
            />
          </Box>
        </VStack>
      </HStack>
    </VStack>
  );
});

export const StoriesSkeleton: FC<{ kind: StoryKind }> = memo(({ kind }) => {
  const storiesRange = range(0, 10).fill(0);
  const skeleton = match(kind)
    .with("ask", () => <AskStorySkeleton />)
    .with("new", () => <NewStorySkeleton />)
    .with("show", () => <>show</>)
    .otherwise(() => <BasicStorySkeleton />);

  return storiesRange.map((v, index) => (
    <Fragment key={`stories-${index}`}>{skeleton}</Fragment>
  ));
});
