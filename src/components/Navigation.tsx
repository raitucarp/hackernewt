"use client";

import { List, ListItem } from "@chakra-ui/react";
import { FC, ReactNode } from "react";

const NavItem: FC<{
  href: string;
  children: ReactNode;
  isSelected?: boolean;
}> = ({ children, href, isSelected = false }) => {
  return (
    <ListItem
      bg={isSelected ? "mauveDarkA.25" : "unset"}
      w="100%"
      p={1}
      rounded="lg"
    >
      {children}
    </ListItem>
  );
};

export const Navigation: FC = () => {
  return (
    <List p={2} fontSize="md" w="100%" spacing={1}>
      <NavItem href="/">Top Stories</NavItem>
      <NavItem href="/stories/best">Best Stories</NavItem>
      <NavItem href="/stories/best">New Stories</NavItem>
      <NavItem href="/stories/best">Ask HN</NavItem>
      <NavItem href="/stories/best">Show HN</NavItem>
      <NavItem href="/stories/best">Jobs</NavItem>
    </List>
  );
};
