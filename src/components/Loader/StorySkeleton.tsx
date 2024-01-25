"use client";

import {
  Box,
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

export const StoriesSkeleton: FC<{ kind: StoryKind }> = memo(({ kind }) => {
  const storiesRange = range(0, 5).fill(0);
  const skeleton = match(kind).otherwise(() => <BasicStorySkeleton />);

  return storiesRange.map((v, index) => (
    <Fragment key={`stories-${index}`}>{skeleton}</Fragment>
  ));
});
