"use client";

import {
  Avatar,
  AvatarBadge,
  AvatarProps,
  Box,
  Link,
  Tooltip,
  useToken,
} from "@chakra-ui/react";
import { FC, useEffect, useState } from "react";
import { createAvatar } from "@dicebear/core";
import { shapes } from "@dicebear/collection";
import { useStoryTitle } from "@/hooks/use-item";

export const StoryAvatar: FC<AvatarProps & { storyId: number }> = ({
  storyId,
  ...props
}) => {
  const { title, loading, error } = useStoryTitle(storyId);
  const colors = useToken("colors", [
    "iris.900",
    "sky.900",
    "mauve.800",
    "mauve.900",
  ]);

  console.log({ colors });

  const avatar = createAvatar(shapes, {
    seed: storyId.toString(),
    backgroundType: ["gradientLinear"],
    shape1: ["line", "polygon", "rectangle", "ellipse"],
    shape2: ["line", "polygon", "rectangle", "ellipse"],
    shape3: ["line", "polygon", "rectangle", "ellipse"],
    shape1Color: [
      ...colors.map((color) => color.replace(/\#/gi, "")),
      "transparent",
    ],
    shape2Color: [
      ...colors.map((color) => color.replace(/\#/gi, "")),
      "transparent",
    ],
    shape3Color: [
      ...colors.map((color) => color.replace(/\#/gi, "")),
      "transparent",
    ],
  });

  const dataUri = avatar.toDataUriSync();
  const [isActive, setIsActive] = useState(false);

  useEffect(() => {
    const hashChange = () => {
      setIsActive(window.location.hash === `#story-${storyId}`);
    };
    window.addEventListener("hashchange", hashChange, false);
    return () => window.removeEventListener("hashchange", hashChange, false);
  }, []);

  return (
    <Tooltip
      id={`tooltip-${storyId}`}
      isDisabled={loading}
      p={0}
      label={
        <Box
          bgColor="mauve.900"
          p={3}
          bgGradient="linear(to-br, mauveDarkA.100, mauveDarkA.25)"
        >
          {title}
        </Box>
      }
      // bgColor="gray.900"
      bgGradient="linear(to-br, mauveA.100, mauveA.25)"
      placement="left-start"
      color="white"
      border="1px solid"
      borderColor="mauveDark.200"
      hasArrow
      zIndex="100"
      bgColor="mauveDark.100"
    >
      <Link href={`#story-${storyId}`}>
        <Avatar {...props} src={dataUri}>
          {isActive && <AvatarBadge boxSize="0.5rem" bg="green.500" />}
        </Avatar>
      </Link>
    </Tooltip>
  );
};
