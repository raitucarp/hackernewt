"use client";

import { Circle, HStack, Icon } from "@chakra-ui/react";
import { FC, ReactNode } from "react";
import { FaList } from "react-icons/fa";

export const CircleIndicator: FC<{ isSelected?: boolean }> = ({
  isSelected = false,
}) => {
  return (
    <Circle size="0.8rem" bg="mauveDark.200" color="mauveDark.800">
      <Icon as={FaList} boxSize="0.4rem" />
    </Circle>
  );
};

export const CirclePagination: FC<{
  pages: number[];
}> = ({ pages }) => {
  return (
    <HStack
      w="100%"
      justify="space-between"
      p={2}
      px={3}
      bgColor="slate.900"
      borderTop="1px solid"
      borderColor="mauveDark.100"
      overflow="hidden"
    >
      {pages.map((v) => (
        <CircleIndicator key={`page-${v}`} />
      ))}
    </HStack>
  );
};
