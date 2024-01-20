"use client";

import { FC, ReactNode } from "react";
import _ from "lodash";
import {
  HStack,
  StackProps,
  VStack,
} from "@chakra-ui/react";

export const UserStoryWrapper: FC<
  StackProps & { children: ReactNode; storyId: number }
> = ({ children, storyId, ...props }) => {
  return (
    <HStack
      w="100%"
      position="relative"
      spacing={0}
      alignItems="stretch"
      bgColor="mauve.900"
      id={`story-${storyId}`}
      {...props}
    >
      {children}
    </HStack>
  );
};



export const UserStoryMainWrapper: FC<{ children: ReactNode }> = ({ children }) => {
  return (
    <VStack flex={1} alignItems="start" justify="start" spacing={0}>
      {children}
    </VStack>
  );
};