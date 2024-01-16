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
import { UserStoryWrapper } from "./StoryWrapper";

export const StickyUserAvatar: FC<Pick<Story, "by">> = ({ by }) => {
  return (
    <VStack
      alignItems="center"
      spacing={0}
      position="sticky"
      top={0}
      zIndex={7}
      py={3}
      px={3}
      bgColor="mauveA.300"
      justify="center"
    >
      <AboutUserPopover username={by}>
        <UserAvatarLink username={by} position="sticky" top={0} />
      </AboutUserPopover>
    </VStack>
  );
};

export const UserStoryStickyAvatar: FC<{ username: string }> = ({
  username,
}) => {
  return (
    <VStack alignItems="center" justify="start" position="relative">
      <StickyUserAvatar by={username} />
      <Divider orientation="vertical" />
    </VStack>
  );
};
