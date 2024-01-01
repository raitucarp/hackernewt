"use client";

import { useComment } from "@/hooks/use-item";
import { Avatar, Card, Flex, Strong, Text } from "@radix-ui/themes";
import { FC } from "react";

export const Comment: FC<{ commentId: number }> = ({ commentId }) => {
  const { data, error } = useComment(commentId);
  return (
    <Card style={{ width: "40vh" }}>
      <Flex direction="row" gap="2" align="start">
        <Avatar
          src={`https://api.dicebear.com/7.x/notionists/svg?seed=${data?.by}&backgroundType=gradientLinear&backgroundRotation=0,360,250&backgroundColor=ffdfbf,ffd5dc`}
          radius="full"
          fallback="A"
          size="2"
        />
        <Flex direction="column">
          <Text as="span" size="2">
            <Strong>{data?.by}</Strong>
          </Text>
          <Text size="2">{data?.text}</Text>
        </Flex>
      </Flex>
    </Card>
  );
};
