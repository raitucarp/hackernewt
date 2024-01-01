import { formatDistanceToNow, fromUnixTime } from "date-fns";

export const timeAgo = (unixTime: number) =>
  formatDistanceToNow(fromUnixTime(unixTime), {
    addSuffix: true,
  });
