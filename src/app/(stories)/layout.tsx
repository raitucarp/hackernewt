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
    </PageWrapper>
  );
}
