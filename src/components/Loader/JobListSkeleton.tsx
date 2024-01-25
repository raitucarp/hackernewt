"use client";

import {
  Box,
  HStack,
  Skeleton,
  SkeletonCircle,
  SkeletonText,
  StackDivider,
  VStack,
} from "@chakra-ui/react";
import { range } from "lodash";

export const JobSkeleton = () => {
  return (
    <VStack w="100%" alignItems="start">
      <HStack w="100%" alignItems="center">
        <Box>
          <SkeletonCircle size="8" startColor="sky.25" endColor="sky.50" />
        </Box>
        <VStack w="100%" alignItems="start">
          <SkeletonText noOfLines={1} spacing="1" skeletonHeight="2" w="30%" />
          <SkeletonText noOfLines={1} spacing="1" skeletonHeight="2" w="50%" />
        </VStack>
      </HStack>
      <SkeletonText noOfLines={3} spacing="2" skeletonHeight="2" w="100%" />
      <Skeleton w="100%" height="2rem" rounded="md" />
    </VStack>
  );
};

export const JobListLoader = () => {
  return (
    <VStack
      w="100%"
      alignItems="start"
      justify="start"
      overflowY="scroll"
      divider={<StackDivider />}
    >
      {range(10).map((v) => (
        <VStack w="100%" p={2} key={v}>
          <JobSkeleton />
        </VStack>
      ))}
    </VStack>
  );
};
