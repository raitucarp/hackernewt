"use client";

import {
  Box,
  BoxProps,
  HStack,
  IconButton,
  StackDivider,
  VStack,
} from "@chakra-ui/react";
import {
  FC,
  LegacyRef,
  ReactNode,
  useCallback,
  useEffect,
  useRef,
  useState,
} from "react";
import { FaArrowRight, FaCaretLeft, FaCaretRight } from "react-icons/fa";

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
    <VStack overflow="hidden" overflowY="scroll" h="100%" flex={1} spacing={2}>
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

export const ShowWrapper: FC<{ children: ReactNode }> = ({ children }) => {
  return (
    <VStack w="100%" my={5} spacing={4}>
      {children}
    </VStack>
  );
};

export const ShowHNCommentWrapper: FC<{ children: ReactNode }> = ({
  children,
}) => {
  const ref = useRef<HTMLDivElement | null>(null);
  const [isAtLeft, setIsAtLeft] = useState(true);
  const [isAtRight, setIsAtRight] = useState(false);

  const calculateScrollLeftRight = useCallback(() => {
    if (!ref || !ref.current) return;
    const element = ref.current;

    const $isAtLeft = Math.abs(element.scrollLeft) < 150;

    setIsAtLeft($isAtLeft);
    setIsAtRight(false);
  }, [ref]);

  const handleScrollLeft = useCallback(() => {
    if (!ref || !ref.current) return;
    const element = ref.current;

    element.scrollLeft -= 150;
    console.log({ a: element.scrollLeft });

    calculateScrollLeftRight();
  }, [ref]);

  const handleScrollRight = useCallback(() => {
    if (!ref || !ref.current) return;
    const element = ref.current;

    element.scrollLeft += 150;

    setIsAtLeft(false);

    const $isAtRight =
      Math.abs(element.scrollWidth - element.scrollLeft - element.clientWidth) <
      1;

    setIsAtRight($isAtRight);
  }, [ref]);

  return (
    <HStack
      overflow="hidden"
      // overflowX="scroll"
      flexWrap="nowrap"
      // w="100%"
      w="100%"
      maxH="15rem"
      alignItems="start"
      spacing={2}
      boxSizing="border-box"
      p={0}
      sx={{
        scrollSnapType: "x proximity",
        scrollPaddingX: "1rem",
        scrollBehavior: "smooth",
      }}
      ref={ref}
      role="group"
      position="relative"
    >
      {!isAtLeft && (
        <VStack
          position="sticky"
          left="-1"
          top="0"
          h="100%"
          justify="center"
          zIndex="35"
          // bgColor="mauveA.300"
          bgGradient="linear(to-r, mauveDarkA.100, mauveA.50)"
          display={isAtLeft ? "none" : "flex"}
        >
          <IconButton
            aria-label="next"
            icon={<FaCaretLeft />}
            isRound
            size="xs"
            variant="ghost"
            onClick={handleScrollLeft}
          />
        </VStack>
      )}
      {children}
      {!isAtRight && (
        <VStack
          position="sticky"
          right="0"
          top="0"
          h="100%"
          justify="center"
          zIndex="35"
          // bgColor="mauveA.300"
          bgGradient="linear(to-l, mauveDarkA.100, mauveA.50)"
          display={isAtRight ? "none" : "flex"}
          // _groupHover={{ display: isAtRight ? "none" : "flex" }}
          onScroll={() => {}}
        >
          <IconButton
            aria-label="next"
            icon={<FaCaretRight />}
            isRound
            size="xs"
            variant="ghost"
            onClick={handleScrollRight}
          />
        </VStack>
      )}
    </HStack>
  );
};
