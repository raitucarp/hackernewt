"use client";

import {
  Badge,
  Box,
  Link as ChakraLink,
  Circle,
  Code,
  Divider,
  Icon,
  ListItem,
  OrderedList,
  Text,
  UnorderedList,
} from "@chakra-ui/react";
import { decode } from "html-entities";
import { FC, ReactNode, createContext, useContext, useState } from "react";
import Markdown, { Components } from "react-markdown";
import remarkGfm from "remark-gfm";
import rehypeParse from "rehype-parse";
import rehypeRemark from "rehype-remark";
import remarkStringify from "remark-stringify";
import rehypeRaw from "rehype-raw";
// @ts-ignore
import emoji from "remark-emoji";

import { unified } from "unified";
import { FaCircle } from "react-icons/fa";

const BlockQuoteElement: (textId: string) => Components["blockquote"] =
  (textId) =>
  ({ children, className, node, ...rest }) => {
    return (
      <Text
        as="blockquote"
        fontSize={"xs"}
        fontStyle="italic"
        fontWeight="thin"
        color="gray.100"
        textIndent="0.8rem"
        bgColor="slate.900"
        opacity="0.9"
        p={3}
        rounded="md"
        marginBlockEnd="0.5rem"
        w="100%"
        role="group"
        sx={{
          ".indicator": { display: "none" },
          "> p": { fontSize: "xs", marginBlock: 0 },
        }}
      >
        {children}
      </Text>
    );
  };

const AnchorElement: (textId: string) => Components["a"] =
  (textId) =>
  ({ children, className, node, href, ...rest }) => {
    return (
      <ChakraLink {...rest} href={href} target="_blank" color="iris.400">
        {children}
      </ChakraLink>
    );
  };

const defaultParagraphCollapsedValue = {
  collapsed: false,
  toggleCollapse: () => {},
};

const ParagraphCollapseContext = createContext(defaultParagraphCollapsedValue);
const CircleParagraph: FC = () => {
  const { collapsed, toggleCollapse } = useContext(ParagraphCollapseContext);
  return (
    <Circle
      size="0.8rem"
      bg="mauve.900"
      position="absolute"
      top={collapsed ? "0" : "50%"}
      left="-1.5rem"
      fontSize="xs"
      transform="translateX(-50%) translateY(-60%)"
      className="indicator"
      as="span"
      cursor="pointer"
      onClick={() => toggleCollapse()}
    >
      <Icon
        as={FaCircle}
        boxSize="0.3rem"
        color="mauve.800"
        className="indicator-circle"
        _groupHover={{ color: "green.500" }}
      />
    </Circle>
  );
};

const ParagraphElement: (
  textId: string,
  indicator: boolean
) => Components["p"] =
  (textId, indicator) =>
  ({ children, className, node, ...rest }) => {
    if (typeof children === "string" && children.match(/^\-{1,}$/gi))
      return <Divider />;

    const [collapsed, setCollapsed] = useState(false);

    return (
      <Text
        fontSize="sm"
        color={collapsed ? "slate.500" : "slate.200"}
        _hover={{
          color: "slate.25",
        }}
        marginBlock="0.4rem"
        position="relative"
        role="group"
        textIndent="0.5rem"
        lineHeight="1.3rem"
        noOfLines={collapsed ? 2 : undefined}
      >
        <ParagraphCollapseContext.Provider
          value={{
            collapsed,
            toggleCollapse() {
              setCollapsed(!collapsed);
            },
          }}
        >
          {indicator && <CircleParagraph />}
        </ParagraphCollapseContext.Provider>
        {children}
      </Text>
    );
  };

const CodeElement: (textId: string) => Components["code"] =
  (textId) =>
  ({ children, className, node, ...rest }) => {
    return (
      <Code
        as="code"
        bgColor="blackAlpha.700"
        border="1px solid"
        borderColor="gray.800"
        display="block"
        p={3}
        rounded="lg"
        marginBlockEnd={2}
        shadow="lg"
        whiteSpace="break-spaces"
        fontSize="xs"
        w="100%"
      >
        {children}
      </Code>
    );
  };

const OL: (textId: string) => Components["ol"] =
  (textId) =>
  ({ children, className, node, ...rest }) => {
    return (
      <OrderedList {...rest} fontSize="x-small">
        {children}
      </OrderedList>
    );
  };

const UL: (textId: string) => Components["ul"] =
  (textId) =>
  ({ children, className, node, ...rest }) => {
    return (
      <UnorderedList {...rest} fontSize="x-small">
        {children}
      </UnorderedList>
    );
  };

const List: (textId: string) => Components["li"] =
  (textId) =>
  ({ children, className, node, ...rest }) => {
    return <ListItem {...rest}>{children}</ListItem>;
  };

const Section: (textId: string) => Components["section"] =
  (textId) =>
  ({ children, className, node, ...rest }) => {
    if (className === "footnotes") {
      return (
        <Box
          {...rest}
          as="section"
          p={2}
          role={"group"}
          bgColor="slate.900"
          w="100%"
          rounded="md"
          sx={{
            "& ol": { margin: 0, padding: 0 },
            "& li": { padding: 0, margin: 0, ml: 3 },
            "& .indicator": { display: "none" },
            "& a": { fontSize: "xs", color: "sky.600" },
            "& h2": { fontSize: "sm", color: "blue.400" },
          }}
        >
          {children}
        </Box>
      );
    }
    return (
      <Box {...rest} as="section">
        {children}
      </Box>
    );
  };

const formatComment = (comment: string, textId: string): string => {
  return unified()
    .use(rehypeParse)
    .use(rehypeRemark)
    .use(remarkStringify)
    .processSync(decode(comment))
    .toString()
    .replace(/\>{1,}/gi, ">")
    .replace(/\\\>/gi, "> ")
    .replace(/\*\>/gi, "> ")
    .replace(/\_\>/gi, "> ")
    .replace(/\\\[(\d+)/gi, "[$1")

    .replace(/\\\</gi, "<")
    .replace(/\>\s{2,}/gi, "> ")
    .replace(/\[(\d+)\]/gi, "[^$1]")
    .replace(/^\s\[(\d+)\]/gi, "[^$1]")
    .replace(/\[\^(\d+)\]\s/gi, "[^$1]:")
    .replace(/\s\[\^(\d+)\]\:/gi, "\n[^$1]:");
};

export type MarkdownTextProps = {
  children: string;
  textId: string;
  indicator?: boolean;
};

export const MarkdownText: FC<MarkdownTextProps> = ({
  textId,
  children,
  indicator = true,
}) => {
  if (!textId) return null;
  const comment = formatComment(children, textId);
  if (comment === "") return null;

  return (
    <Markdown
      rehypePlugins={[rehypeRaw]}
      disallowedElements={["version"]}
      remarkPlugins={[remarkGfm]}
      components={{
        a: AnchorElement(textId),
        p: ParagraphElement(textId, indicator),
        code: CodeElement(textId),
        blockquote: BlockQuoteElement(textId),
        ol: OL(textId),
        ul: UL(textId),
        li: List(textId),
        section: Section(textId),
      }}
    >
      {comment}
    </Markdown>
  );
};
