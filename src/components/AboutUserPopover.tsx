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
import { DataLoader } from "./DataLoader";

const AboutUserPopoverBody: FC<{ username: string }> = ({ username }) => {
  const { loading, user, error } = useAboutUser(username);

  console.log({ user });
  return (
    <PopoverBody
      bgGradient="linear(to-br, mauve.900, mauveA.200)"
      backdropBlur={"8px"}
      zIndex="8 !important"
    >
      <DataLoader
        error={error}
        isLoading={loading}
        onLoading={
          <VStack
            justify="center"
            h="100%"
            w="100%"
            alignItems="center"
            minH="5rem"
          >
            <Spinner size="md" color="mauve.700" />
          </VStack>
        }
        onError={<>error</>}
        data={user}
      >
        <VStack alignItems="start" p={2} whiteSpace="break-spaces">
          <HStack alignItems="center">
            <UserAvatarLink username={user?.id!} size="md" />
            <VStack alignItems="start" justify="center" spacing={0}>
              <Heading fontSize="md" color="slate.300">
                {user?.id}
              </Heading>
              {user?.created && (
                <Text as="span" fontSize="sm" color="slate.600">
                  joined {timeAgo(user?.created)}
                </Text>
              )}
            </VStack>
          </HStack>
          <VStack
            alignItems="start"
            justify="start"
            spacing={0}
            wordBreak="break-word"
          >
            {!user?.about ? (
              <Text fontSize="xs" fontStyle="italic" color="mauve.600">
                {"<No bio>"}
              </Text>
            ) : (
              <MarkdownText
                textId={user?.id.toString()!}
                fontSize="sm"
                textIndent="unset"
              >
                {user?.about!}
              </MarkdownText>
            )}
          </VStack>
          <StatGroup width="80%">
            <Stat colorScheme="blue">
              <StatLabel fontWeight="bold">Karma</StatLabel>
              <StatNumber color="green.300">{user?.karma}</StatNumber>
            </Stat>
            <Stat>
              <StatLabel fontWeight="bold">Submitted</StatLabel>
              <StatNumber color="blue.300">{user?.submitted.length}</StatNumber>
            </Stat>
          </StatGroup>
        </VStack>
      </DataLoader>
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
