"use client";

import { Box, HStack, StackDivider, VStack } from "@chakra-ui/react";
import { FC, ReactNode } from "react";

export const PageWrapper: FC<{ children: ReactNode }> = ({ children }) => {
  return (
    <HStack
      w="100vw"
      h="100vh"
      divider={<StackDivider borderColor="mauveDark.300" />}
      spacing={0}
    >
      {children}
    </HStack>
  );
};

export const NavWrapper: FC<{ children: ReactNode }> = ({ children }) => {
  return (
    <VStack
      h="100vh"
      w="15rem"
      alignItems="start"
      divider={<StackDivider borderColor="mauveDark.300" />}
      spacing={0}
    >
      {children}
    </VStack>
  );
};

export const MainWrapper: FC<{ children: ReactNode }> = ({ children }) => {
  return (
    <VStack
      h="100vh"
      flex={5}
      divider={<StackDivider borderColor="mauveDark.300" />}
      spacing={0}
    >
      {children}
    </VStack>
  );
};

export const LiveWrapper: FC<{ children: ReactNode }> = ({ children }) => {
  return (
    <VStack
      h="100vh"
      maxW="19rem"
      flex={3}
      spacing={0}
      divider={<StackDivider borderColor="mauveDark.300" />}
    >
      {children}
    </VStack>
  );
};

export const StoryCommentWrapper: FC<{ children: ReactNode }> = ({
  children,
}) => {
  return (
    <Box
      // spacing={0}
      width="100%"
      // divider={<StackDivider borderColor="mauveDark.300" />}
      sx={{ columnCount: [1, 2, 3], columnGap: "1rem" }}
      pr="1rem"
      rounded="lg"
    >
      {children}
    </Box>
  );
};
