"use client";

import {
  Badge,
  Box,
  Link as ChakraLink,
  Circle,
  Code,
  Divider,
  Icon,
  LinkProps,
  ListItem,
  OrderedList,
  Text,
  TextProps,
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
import remarkHtml from "remark-parse";
// @ts-ignore
import emoji from "remark-emoji";

import { unified } from "unified";
import { FaCircle } from "react-icons/fa";
import { trim } from "lodash";
import rehypeSanitize from "rehype-sanitize";
import rehypeStringify from "rehype-stringify";
import remarkParse from "remark-parse";
import remarkRehype from "remark-rehype";

const BlockQuoteElement: (textId: string) => Components["blockquote"] =
  (textId) =>
  ({ children, className, node, ...rest }) => {
    return (
      <Text
        as="blockquote"
        fontSize={"xs"}
        fontStyle="italic"
        fontWeight="thin"
        color="mauve.300"
        textIndent="0.8rem"
        opacity="0.9"
        p={3}
        rounded="md"
        // marginBlockEnd="0.5rem"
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
    const newProps: LinkProps = {
      href: decodeURI(href!),
      id: undefined,
      target: "_blank",
    };

    if (/\.{1,}\]\(/gi.test(newProps.href!)) return;

    const text = newProps.href?.match(/http(s?)\:/gi)
      ? newProps.href
      : children;

    if (newProps.href!.match(/\#user\-content\-fn\-/gi)) {
      const footnoteId = newProps.href!.replace(/\#user\-content\-fn\-/, "");
      newProps.href = `#comment-${textId}-footnote-${footnoteId}`;
      newProps.id = `comment-${textId}-footnote-ref-${footnoteId}`;
      newProps.target = "_self";
      newProps.sx = {
        scrollMarginTop: "15rem",
      };
    }

    if (newProps.href!.match(/\#user\-content\-fnref/gi)) {
      const footnoteId = newProps.href!.replace(/\#user\-content\-fnref\-/, "");
      newProps.href = `#comment-${textId}-footnote-ref-${footnoteId}`;
      newProps.id = `comment-${textId}-footnote-${footnoteId}`;
      newProps.target = "_self";
      newProps.sx = { scrollMarginTop: "15rem" };
    }

    return (
      <ChakraLink {...newProps} color="iris.400" wordBreak="break-word">
        {text}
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
      top={"50%"}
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
  indicator: boolean,
  textProps?: TextProps
) => Components["p"] =
  (textId, indicator, textProps = { fontSize: "small" }) =>
  ({ children, className, node, ...rest }) => {
    if (typeof children === "string" && children.match(/^\-{1,}$/gi))
      return <Divider />;

    const [collapsed, setCollapsed] = useState(false);

    return (
      <Text
        color={collapsed ? "slate.400" : "slate.200"}
        _hover={{
          color: "slate.25",
        }}
        marginBlock="0.4rem"
        position="relative"
        role="group"
        textIndent="0.5rem"
        lineHeight="1.3rem"
        noOfLines={collapsed ? 1 : undefined}
        overflowX="visible"
        overflowY={collapsed ? "clip" : "unset"}
        wordBreak="break-word"
        {...textProps}
      >
        {indicator && (
          <ParagraphCollapseContext.Provider
            value={{
              collapsed,
              toggleCollapse: () => setCollapsed(!collapsed),
            }}
          >
            <CircleParagraph />
          </ParagraphCollapseContext.Provider>
        )}

        {children}
      </Text>
    );
  };

const CodeElement: (textId: string) => Components["code"] =
  (textId) =>
  ({ children, className, node, ...rest }) => {
    return (
      <Code
        {...rest}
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
      <OrderedList {...rest} fontSize="sm">
        {children}
      </OrderedList>
    );
  };

const UL: (textId: string) => Components["ul"] =
  (textId) =>
  ({ children, className, node, ...rest }) => {
    return (
      <UnorderedList
        // {...rest}
        fontSize="sm"
        position="relative"
        _before={{
          content: '""',
          display: "inline-block",
          w: "1px",
          bg: "mauveDarkA.200",
          position: "absolute",
          left: "-5%",
          transform: "translateX(-50%)",
          top: "0",
          h: "calc(100%)",
        }}
        sx={{
          li: {
            position: "relative",
            paddingBlock: "0.5rem",

            "&::marker": {
              content: '""',
            },
            "&:before": {
              content: '""',
              display: "inline-block",
              w: "0.35rem",
              h: "0.35rem",
              bg: "mauveDark.500",
              position: "absolute",
              left: "-5%",
              transform: "translate(-50%)",
              top: "50%",
              rounded: "full",
            },
          },

          "& li:last-of-type:before": { border: "none" },
          "& .indicator": { display: "none" },
        }}
      >
        {children}
      </UnorderedList>
    );
  };

const LIST: (textId: string) => Components["li"] =
  (textId) =>
  ({ children, className, node, ...rest }) => {
    return (
      <Box
        {...rest}
        as="li"
        color="sage.400"
        sx={{ "& blockquote": { marginLeft: "3rem" } }}
      >
        {children}
      </Box>
    );
  };

const Section: (textId: string) => Components["section"] =
  (textId) =>
  ({ children, className, node, ...rest }) => {
    if (className === "footnotes") {
      return (
        <Box
          // {...rest}
          as="section"
          p={2}
          bgColor="mauveDark.50"
          w="100%"
          rounded="md"
          sx={{
            "& ol p": { margin: 0, padding: 0, fontSize: "xs" },
            "& ul p": { margin: 0, padding: 0, fontSize: "xs" },
            "& li": { padding: 0, margin: 0 },
            "& .indicator": { display: "none" },
            "& a": { fontSize: "xs", color: "sky.600" },
            "& h2": { fontSize: "sm", color: "blue.400" },
            "li::marker": { fontSize: "xs" },
          }}
        >
          {children}
        </Box>
      );
    }
    return (
      <Box
        // {...rest}
        as="section"
      >
        {children}
      </Box>
    );
  };

const Sup: (textId: string) => Components["sup"] =
  (textId) =>
  ({ children, className, node, ...rest }) => {
    return (
      <Badge
        as="sup"
        colorScheme="blue"
        verticalAlign="super"
        size="xs"
        rounded="full"
        display="inline"
        margin="0"
        sx={{ "& a": { fontSize: "xs", padding: 0, display: "inline" } }}
      >
        {children}
      </Badge>
    );
  };

const HR: (textId: string) => Components["hr"] = (textId) => () =>
  <Divider orientation="horizontal" w="100%" />;

const SPAN: (textId: string) => Components["span"] =
  (textId) =>
  ({ children, className, node, ...rest }) => {
    if (className === "quoted-text") {
      return (
        <Text as="span" color="mauve.200" bgColor="yellowDarkA.100">
          {children}
        </Text>
      );
    }
    return <Text as="span">{children}</Text>;
  };

const markToHtml = (markdown: string) => {
  try {
    return (
      unified()
        .use(remarkParse)
        .use(remarkRehype)
        // .use(rehypeDocument)
        // .use(rehypeFormat)
        .use(rehypeStringify)
        .processSync(markdown)
        .toString()
    );
  } catch (err) {
    return markdown;
  }
};

const formatComment = (comment: string, textId: string): string => {
  try {
    let newComment = unified()
      .use(rehypeParse)
      .use(rehypeRemark)
      .use(remarkStringify)
      .processSync(decode(comment))
      .toString();

    newComment = trim(newComment, "\n\r");
    newComment = newComment.replace(/\n\\([\-\<\*])/gi, "\n$1");

    // [1] to [^1]
    newComment = newComment.replace(/\[(\d+)\]/gi, "[^$1]");
    // \[^1] to [^1]
    newComment = newComment.replace(/\\\[\^(\d+)\]/gi, "[^$1]");

    // >> to >
    newComment = newComment.replace(/\\\>{2,}/gi, ">");
    newComment = newComment.replace(/\>{2,}/gi, ">");

    newComment = newComment.replace(/\-{1,}(\n|\r|\n\r)(?!(\|))/gi, "<hr>\n");

    // \> to >
    newComment = newComment.replace(/\\\>/gi, ">");
    newComment = newComment.replace(
      /(\n|\r|\n\r)(\s?)\[\^(\d+)\]/gi,
      "\n\r[^$3]: "
    );

    newComment = newComment.replace(/\[\^(\d+)\](\:{1,})/gi, "[^$1]:");

    // [^1][ to [^1]: [
    newComment = newComment.replace(/\[\^(\d+)\]\[(?!\^)/gi, "[^$1]: [");
    newComment = newComment.replace(/\s\[\^(\d+)\]\:\s/gi, "\n[^$1]: ");
    newComment = newComment.replace(/\[\^(\d+)\]\:\s\:/gi, "[^$1]: ");

    // newComment = newComment.replace(/(\>\s){2,}/gi, ">\n> ");

    newComment = newComment.replace(
      /((\n|\r|\n\r)?(?![\S\–]))([\d]+)(\\?)[\.\)]\s(.*)(?!(\n|\r|\n\r))/gi,
      (...group) => {
        const content = group[5];
        const start = group[3];

        if (typeof content === "undefined" || content === "") return start;
        return `<ol start=${start}><li>${content}</li></ol>`;
      }
    );
    newComment = newComment.replace(
      /((\n|\r|\n\r))([\d]+)(\\?)([\.\)]?)(\s{1,})(.*)([\.]?)/gi,
      (...group) => {
        const content = group[7];
        const start = group[3];
        if (typeof content === "undefined" || content === "") return start;
        return `<ol start=${start}><li>${content}</li></ol>`;
      }
    );

    newComment = newComment.replace(
      /((\n|\r|\n\r)?)([\d]+)(\\?)[\)]\s(.*)(?!(\n|\r|\n\r))/gi,
      (...group) => {
        const content = group[5];
        const start = group[3];
        if (typeof content === "undefined" || content === "") return start;
        return `<ol start=${start}><li>${content}</li></ol>`;
      }
    );

    // newComment = newComment.replace(
    //   /((\n|\r|\n\r)(?![A-Za-z0-9])?)(\\?)[\*\-]\s{1}(.*)/gi,
    //   (...group) => {
    //     const content = markToHtml(group[4]);
    //     console.log({ textId, group, content });
    //     return `<ul><li>${content}</li></ul>`;
    //   }
    // );

    newComment = newComment.replace(/\n\*\>\s/gi, "\n> ");
    newComment = newComment.replace(/\\\<hr\>/gi, "---");
    newComment = newComment.replace(/(["])(?:(?=(\\?))\2.)*?\1/gi, (group) => {
      return `<span class='quoted-text'>${group}</span>`;
    });

    // newComment = newComment.replace(/([*]){1}(?:(?=(\\?))\2.)*?\1/gi, (group) => {
    //   if (group === "**") return "**";

    //   return group;
    // });

    return newComment;
  } catch {
    return comment;
  }
};

export type MarkdownTextProps = {
  children: string;
  textId: string;
  indicator?: boolean;
};

export const MarkdownText: FC<MarkdownTextProps & TextProps> = ({
  textId,
  children,
  indicator = true,
  ...textProps
}) => {
  try {
    if (!textId) return null;
    const comment = formatComment(children, textId);
    if (comment === "") return null;

    return (
      <Markdown
        rehypePlugins={[rehypeRaw]}
        disallowedElements={["version"]}
        remarkPlugins={[
          remarkGfm,
          remarkHtml,
          [
            emoji,
            {
              padSpaceAfter: true,
              emoticon: true,
            },
          ],
        ]}
        components={{
          a: AnchorElement(textId),
          p: ParagraphElement(textId, indicator, textProps),
          code: CodeElement(textId),
          blockquote: BlockQuoteElement(textId),
          ol: OL(textId),
          ul: UL(textId),
          li: LIST(textId),
          section: Section(textId),
          sup: Sup(textId),
          hr: HR(textId),
          span: SPAN(textId),
        }}
      >
        {comment}
      </Markdown>
    );
  } catch (err) {
    console.error(err);
    return null;
  }
};
