"use client";

import { Box, BoxProps, HStack, StackDivider, VStack } from "@chakra-ui/react";
import { FC, ReactNode } from "react";

export const PageWrapper: FC<{ children: ReactNode }> = ({ children }) => {
  return (
    <HStack
      w="100vw"
      h="100vh"
      divider={<StackDivider borderColor="mauveDark.300" />}
      spacing={0}
      justify="stretch"
    >
      {children}
    </HStack>
  );
};

export const NavWrapper: FC<{ children: ReactNode }> = ({ children }) => {
  return (
    <VStack
      h="100vh"
      minW="15rem"
      w="15rem"
      minH="15rem"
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
      divider={<StackDivider borderColor="mauveDark.300" />}
      spacing={0}
      wordBreak="break-word"
      flex={1}
      overflowX="hidden"
    >
      {children}
    </VStack>
  );
};

export const LiveWrapper: FC<{ children: ReactNode }> = ({ children }) => {
  return (
    <VStack
      h="100vh"
      w="19rem"
      minW="19rem"
      spacing={0}
      divider={<StackDivider borderColor="mauveDark.300" />}
    >
      {children}
    </VStack>
  );
};

export const StoryCommentWrapper: FC<
  {
    children: ReactNode;
    columnCount?: number[];
  } & BoxProps
> = ({ children, columnCount = [1, 2, 3], ...props }) => {
  return (
    <Box
      width="100%"
      sx={{ columnCount, columnGap: "0.5rem", columnFill: "balance" }}
      pr="1rem"
      rounded="lg"
      {...props}
    >
      {children}
    </Box>
  );
};

export const StoriesWrapper: FC<{ children: ReactNode }> = ({ children }) => {
  return (
    <HStack
      w="100%"
      flex={1}
      alignItems="start"
      overflow="hidden"
      spacing={0}
      divider={<StackDivider borderColor="mauveDark.100" />}
    >
      {children}
    </HStack>
  );
};

export const StoriesWrapperScroll: FC<{ children: ReactNode }> = ({
  children,
}) => {
  return (
    <VStack overflow="hidden" overflowY="scroll" h="100%" flex={1} spacing={4}>
      {children}
    </VStack>
  );
};

export const StoriesCardWrapper: FC<{ children: ReactNode }> = ({
  children,
}) => {
  return (
    <Box
      width="100%"
      sx={{
        columnCount: [1, 2, 2],
        columnGap: "1rem",
        columnFill: "balance",
        columnRule: "5px dashed",
        columnRuleColor: "var(--hackernewt-colors-mauveDarkA-25)",
      }}
      rounded="lg"
      p={5}
    >
      {children}
    </Box>
  );
};

export const CommentWrapper: FC<{ children: ReactNode } & BoxProps> = ({
  children,
  ...props
}) => {
  return (
    <Box
      marginBlock="1rem"
      w="100%"
      display="inline-block"
      rounded="lg"
      {...props}
    >
      {children}
    </Box>
  );
};
