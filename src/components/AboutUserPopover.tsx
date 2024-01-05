"user client";

import { useAboutUser } from "@/hooks/use-user";
import {
  Box,
  HStack,
  Heading,
  Popover,
  PopoverArrow,
  PopoverBody,
  PopoverCloseButton,
  PopoverContent,
  PopoverTrigger,
  Portal,
  Spinner,
  Stat,
  StatGroup,
  StatLabel,
  StatNumber,
  Text,
  VStack,
} from "@chakra-ui/react";
import { FC, ReactNode } from "react";
import { UserAvatarLink } from "./UserAvatar";
import { decode } from "html-entities";
import { timeAgo } from "@/utils/time";
import { MarkdownText } from "./MarkdownText";

const AboutUserPopoverBody: FC<{ username: string }> = ({ username }) => {
  const { data, error } = useAboutUser(username);
  return (
    <PopoverBody
      bgGradient="linear(to-br, mauve.900, mauveA.200)"
      backdropBlur={"8px"}
      zIndex="8 !important"
    >
      {!data ? (
        <Spinner />
      ) : (
        <VStack alignItems="start" p={2}>
          <HStack alignItems="start">
            <UserAvatarLink username={data.id} size="md" />
            <VStack alignItems="start" justify="center" spacing={0}>
              <Heading fontSize="md" color="slate.300">
                {data.id}
              </Heading>
              <Text as="span" fontSize="sm" color="slate.600">
                joined {timeAgo(data.created)}
              </Text>
            </VStack>
          </HStack>
          <VStack
            alignItems="start"
            justify="start"
            spacing={0}
            wordBreak="break-word"
          >
            <Text
              fontSize="sm"
              color="mauve.400"
              fontStyle={!data.about ? "italic" : "normal"}
            >
              {!data.about ? (
                "<No bio>"
              ) : (
                <MarkdownText textId={data.id}>{data.about}</MarkdownText>
              )}
            </Text>
          </VStack>
          <StatGroup width="80%">
            <Stat colorScheme="blue">
              <StatLabel fontWeight="bold">Karma</StatLabel>
              <StatNumber color="green.300">{data.karma}</StatNumber>
            </Stat>
            <Stat>
              <StatLabel fontWeight="bold">Submitted</StatLabel>
              <StatNumber color="blue.300">{data.submitted.length}</StatNumber>
            </Stat>
          </StatGroup>
        </VStack>
      )}
    </PopoverBody>
  );
};

export const AboutUserPopover: FC<{
  children: ReactNode;
  username: string;
}> = ({ children, username }) => {
  return (
    <Popover
      returnFocusOnClose={false}
      // isOpen={isOpen}
      // onClose={onClose}
      // closeOnBlur={false}
      isLazy
      trigger="hover"
      preventOverflow
      boundary="scrollParent"
    >
      <PopoverTrigger>{children}</PopoverTrigger>

      <PopoverContent bgColor="slateA.900">
        <PopoverArrow bgColor="slate.900" />
        <PopoverCloseButton />
        <AboutUserPopoverBody username={username} />
      </PopoverContent>
    </Popover>
  );
};
