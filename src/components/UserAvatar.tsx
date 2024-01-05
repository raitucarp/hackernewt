"use client";

import { Avatar, AvatarProps } from "@chakra-ui/react";
import { FC } from "react";
import { AboutUserPopover } from "./AboutUserPopover";
import Link from "next/link";

export const UserAvatar: FC<AvatarProps & { username: string }> = ({
  username,
  ...props
}) => {
  return (
    <Avatar
      src={`https://api.dicebear.com/7.x/notionists/svg?seed=${username}&backgroundType=gradientLinear&backgroundRotation=0,360,250&backgroundColor=ffdfbf,ffd5dc`}
      rounded="full"
      {...props}
      userSelect="none"
      draggable="false"
      cursor="pointer"
      name={username}
    />
  );
};

export const UserAvatarLink: FC<AvatarProps & { username: string }> = ({
  username,
  ...props
}) => {
  return (
    <Link href={`/user/${username}`}>
      <UserAvatar username={username} {...props} />
    </Link>
  );
};
