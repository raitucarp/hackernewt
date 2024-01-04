import { ReactNode } from "react";
import { IconType } from "react-icons";
import { FaNewspaper } from "react-icons/fa";
import {
  FiArrowUp,
  FiBriefcase,
  FiHelpCircle,
  FiSmartphone,
  FiThumbsUp,
} from "react-icons/fi";

export type Nav = {
  href: string;
  label: string;
  icon: IconType;
};

export const navigations: Nav[] = [
  { label: "Top Stories", href: "/", icon: FiArrowUp },
  { label: "Best Stories", href: "/stories/best", icon: FiThumbsUp },
  { label: "New Stories", href: "/stories/new", icon: FaNewspaper },
  { label: "Ask HN", href: "/stories/ask", icon: FiHelpCircle },
  { label: "Show HN", href: "/stories/show", icon: FiSmartphone },
  { label: "Jobs", href: "/stories/job", icon: FiBriefcase },
];
