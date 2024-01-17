import { StyleFunctionProps, ThemeConfig, extendTheme } from "@chakra-ui/react";
import { mode } from "@chakra-ui/theme-tools";

import * as colors from "@radix-ui/colors";

type Scale = 0 | 25 | 50 | 100 | 200 | 300 | 400 | 500 | 600 | 700 | 800 | 900;
const colorKey: Scale[] = [
  0, 25, 50, 100, 200, 300, 400, 500, 600, 700, 800, 900,
];

const convertScale = (color: {
  [key: string]: string;
}): { [key in Scale]: string } => {
  const newScales = Object.keys(color).map((v, index) => ({
    [colorKey[index]]: color[v],
  }));

  return Object.assign({}, ...newScales);
};

const $colors = Object.assign(
  {},
  ...Object.keys(colors).map((colorName) => ({
    [colorName]: convertScale((colors as any)[colorName]),
  }))
);

const config: ThemeConfig = {
  initialColorMode: "dark",
  useSystemColorMode: false,
  cssVarPrefix: "hackernewt",
};

export const theme = extendTheme({
  config,
  colors: $colors,
  styles: {
    global: (props: StyleFunctionProps) => ({
      "html, body": {
        fontFamily: "body",
        bg: mode("mauve.50", "mauve.900")(props),
        display: "flex",
        height: "100vh",
        overflow: "hidden",
      },

      "*": {
        scrollbarWidth: "thin",
        scrollbarColor: "sage.600 sage.800",
        scrollBehavior: "smooth",
      },

      /* Chrome, Edge and Safari */
      "*::-webkit-scrollbar": {
        height: "0.3rem",
        width: "0.3rem",
      },

      "*::-webkit-scrollbar-track": {
        rounded: "sm",
        backgroundColor: "sage.900",
      },

      "*::-webkit-scrollbar-track:hover": {
        backgroundColor: "sage.800",
      },

      "*::-webkit-scrollbar-track:active": {
        backgroundColor: "sage.800",
      },

      "*::-webkit-scrollbar-thumb": {
        rounded: "sm",
        backgroundColor: "slate.600",
      },

      "*::-webkit-scrollbar-thumb:hover": {
        backgroundColor: "slate.500",
      },

      "*::-webkit-scrollbar-thumb:active": {
        backgroundColor: "slate.400",
      },
      "p:has(sup :target)": {
        backgroundColor: "mauveDark.200",
      },
    }),
  },
  fonts: {
    heading: "var(--font-poppins)",
    body: "var(--font-montserrat)",
  },
});
