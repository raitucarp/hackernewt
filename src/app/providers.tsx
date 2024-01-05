"use client";

import { ChakraProvider } from "@chakra-ui/react";
import { ThemeProvider } from "next-themes";
import { theme } from "./theme";
import { Next13ProgressBar } from "next13-progressbar";
import { mauveDark } from "@radix-ui/colors";

export function Providers({ children }: { children: React.ReactNode }) {
  return (
    <ChakraProvider theme={theme}>
      <ThemeProvider>{children}</ThemeProvider>
      <Next13ProgressBar
        height="4px"
        color={mauveDark.mauve7}
        options={{ showSpinner: true }}
        showOnShallow
      />
    </ChakraProvider>
  );
}
