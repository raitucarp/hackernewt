"use client";

import { Divider, List, ListIcon, ListItem, VStack } from "@chakra-ui/react";
import { FC, ReactNode } from "react";
import { IconType } from "react-icons";
import { Link } from "@chakra-ui/next-js";
import { usePathname } from "next/navigation";
import { navigations } from "@/fixtures/nav";
import { StoryAvatar } from "./StoryAvatar";

const NavItem: FC<{
  href: string;
  children: ReactNode;
  isSelected?: boolean;
  icon: IconType;
}> = ({ children, href, isSelected = false, icon }) => {
  return (
    <ListItem
      bg={isSelected ? "mauveDarkA.50" : "unset"}
      w="100%"
      p={0}
      rounded="full"
      alignItems={"center"}
      role="group"
      fontSize="xl"
      fontWeight={isSelected ? "bold" : "normal"}
    >
      <Link
        href={href}
        _groupHover={{ bg: "mauveDarkA.50", textDecor: "none" }}
        p={2}
        px={3}
        display="block"
        rounded="full"
        textDecor="none"
      >
        <ListIcon as={icon} />
        {children}
      </Link>
    </ListItem>
  );
};

export const Navigation: FC = () => {
  const pathname = usePathname();

  return (
    <List p={3} px={2} w="100%" spacing={2}>
      {navigations.map(({ href, icon, label }) => (
        <NavItem
          href={href}
          icon={icon}
          isSelected={pathname === href}
          key={label}
        >
          {label}
        </NavItem>
      ))}
    </List>
  );
};

export const StoryNavigation: FC<{
  storyIds: number[];
}> = ({ storyIds }) => {
  return (
    <VStack
      h="100%"
      justify="space-between"
      py={3}
      px={2}
      divider={
        <Divider
          orientation="vertical"
          h="100%"
          border="1px solid"
          borderColor="mauveDark.400"
        />
      }
    >
      {storyIds.length > 0 &&
        storyIds
          .slice(0, 10)
          .map((storyId) => (
            <StoryAvatar storyId={storyId} size="xs" key={storyId} />
          ))}
    </VStack>
  );
};
