"use client";

import { Story, useStory } from "@/hooks/use-item";
import { FC, ReactNode } from "react";
import { AskComment, UserComment } from "../Comment";
import _ from "lodash";
import {
  Badge,
  Box,
  Button,
  ButtonGroup,
  Circle,
  Divider,
  HStack,
  Heading,
  Link,
  SimpleGrid,
  StackDivider,
  StackProps,
  Tag,
  TagLabel,
  TagLeftIcon,
  Text,
  VStack,
} from "@chakra-ui/react";
import { UserAvatar, UserAvatarLink } from "../UserAvatar";
import { AboutUserPopover } from "../AboutUserPopover";
import { StoryCommentWrapper } from "../Wrapper";
import { timeAgo } from "@/utils/time";
import { StoryKind } from "@/hooks/use-stories";
import { match } from "ts-pattern";
import { DataLoader } from "../DataLoader";
import { MarkdownText } from "../MarkdownText";
import { User, useAboutUser } from "@/hooks/use-user";
import { FaCircle, FaCommentDots, FaRegSmile } from "react-icons/fa";
import { AskedByUserInfo } from "../UserInfo";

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