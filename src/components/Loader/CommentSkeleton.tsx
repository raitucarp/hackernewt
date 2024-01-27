"use client";

import {
  Box,
  Divider,
  HStack,
  SkeletonCircle,
  SkeletonText,
  VStack,
} from "@chakra-ui/react";
import { random } from "lodash";
import { FC, memo } from "react";

export const CommentSkeleton = memo(() => {
  const numOfCommentLines = random(3, 8);
  return (
    <Box display="inline-block" w="100%">
      <HStack w="100%" p={2} alignItems="stretch">
        <VStack position="relative">
          <Box>
            <SkeletonCircle
              size="8"
              startColor="orangeDarkA.25"
              endColor="orangeDarkA.50"
            />
          </Box>
          <Divider
            orientation="vertical"
            borderWidth="1px solid"
            borderColor="mauveDark.400"
          />
        </VStack>
        <VStack flex={1} alignItems="start">
          <HStack w="100%" justify="space-between" alignItems="start">
            <VStack flex={1} alignItems="start">
              <SkeletonText
                noOfLines={1}
                spacing="1"
                skeletonHeight="2"
                fontSize="xs"
                w="30%"
                startColor="mauveDark.400"
                endColor="mauveDark.500"
              />
              <SkeletonText
                noOfLines={1}
                spacing="1"
                skeletonHeight="2"
                w="50%"
                startColor="mauveDark.300"
                endColor="mauveDark.400"
              />
            </VStack>
            <VStack flex={1} alignItems="end">
              <SkeletonText
                noOfLines={1}
                spacing="1"
                skeletonHeight="3"
                w="4rem"
                startColor="skyA.100"
                endColor="skyA.300"
              />
              <SkeletonText
                noOfLines={1}
                spacing="1"
                skeletonHeight="2"
                w="3rem"
                startColor="mauveDark.300"
                endColor="mauveDark.400"
              />
            </VStack>
          </HStack>
          <SkeletonText
            noOfLines={numOfCommentLines}
            spacing="2"
            skeletonHeight="2"
            w="100%"
            startColor="mauveDark.200"
            endColor="mauveDark.300"
          />
        </VStack>
      </HStack>
    </Box>
  );
});

export const AskCommentSkeleton: FC = () => {
  const answeredWidth = random(7, 10);
  return (
    <VStack w="100%" alignItems="start">
      <HStack justify="space-between" w="100%">
        <SkeletonText
          noOfLines={1}
          spacing="2"
          skeletonHeight="2"
          w={`${answeredWidth}rem`}
          startColor="mauveDark.200"
          endColor="mauveDark.300"
        />
        <SkeletonText
          noOfLines={1}
          spacing="2"
          skeletonHeight="2"
          w={`4rem`}
          startColor="blueA.200"
          endColor="blueA.300"
        />
      </HStack>
      <HStack w="100%">
        <Box>
          <SkeletonCircle
            size="8"
            startColor="orangeDarkA.25"
            endColor="orangeDarkA.50"
          />
        </Box>
        <VStack flex={1} alignItems="start">
          <SkeletonText
            noOfLines={1}
            spacing="2"
            skeletonHeight="2"
            w={`3rem`}
            startColor="mauveDark.200"
            endColor="mauveDark.300"
          />
          <SkeletonText
            noOfLines={1}
            spacing="2"
            skeletonHeight="2"
            w={`3rem`}
            startColor="mauveDark.200"
            endColor="mauveDark.300"
          />
        </VStack>
        <HStack>
          <SkeletonText
            noOfLines={1}
            spacing="2"
            skeletonHeight="4"
            w={`3rem`}
            startColor="mauveDark.200"
            endColor="mauveDark.300"
          />
          <SkeletonText
            noOfLines={1}
            spacing="2"
            skeletonHeight="4"
            w={`3rem`}
            startColor="mauveDark.200"
            endColor="mauveDark.300"
          />
        </HStack>
      </HStack>
      <VStack w="100%" spacing={"2rem"} alignItems="start">
        <SkeletonText
          noOfLines={3}
          spacing="2"
          skeletonHeight="2"
          w={`100%`}
          startColor="mauveDark.200"
          endColor="mauveDark.300"
        />
        <SkeletonText
          noOfLines={2}
          spacing="2"
          skeletonHeight="2"
          w={`80%`}
          startColor="mauveDark.200"
          endColor="mauveDark.300"
        />
      </VStack>
    </VStack>
  );
};
