import { JobList } from '@/components/JobList';
import { ItemUpdates, ProfileUpdates } from "@/components/LiveUpdates";
import { Navigation } from "@/components/Navigation";
import {
  LiveWrapper,
  MainWrapper,
  NavWrapper,
  PageWrapper,
} from "@/components/Wrapper";
import { ReactNode } from "react";

export default function Layout({ children }: { children: ReactNode }) {
  return (
    <PageWrapper>
      <NavWrapper>
        <Navigation />
        <JobList />
      </NavWrapper>
      <MainWrapper>{children}</MainWrapper>
      <LiveWrapper>
        <ProfileUpdates />
        <ItemUpdates />
      </LiveWrapper>
      {/* <Flex direction={"column"} height="100%" style={{ overflow: "hidden" }}>
        <Box>vava</Box>
        <ScrollArea type="always" scrollbars="vertical">
          <Box>vavav</Box>
        </ScrollArea>
      </Flex>
      <Flex direction="column" style={{ overflow: "hidden" }} height="100%">
        {children}
      </Flex>
      <Box>rerer</Box> */}
    </PageWrapper>
  );
}
