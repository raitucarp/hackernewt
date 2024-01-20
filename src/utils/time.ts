import { formatDistanceToNow, fromUnixTime } from "date-fns";

export const timeAgo = (unixTime: number) => {
  try {
    return formatDistanceToNow(fromUnixTime(unixTime), {
      addSuffix: true,
    });
  } catch {
    return;
  }
};
