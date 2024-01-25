import {
  FormatDistanceToNowOptions,
  formatDistanceToNow,
  fromUnixTime,
} from "date-fns";

export const timeAgo = (
  unixTime: number,
  options?: FormatDistanceToNowOptions
) => {
  try {
    return formatDistanceToNow(fromUnixTime(unixTime), {
      addSuffix: true,
      ...options,
    });
  } catch {
    return;
  }
};
