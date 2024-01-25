"use client";

import { AvatarGroup, Box, SkeletonCircle } from "@chakra-ui/react";
import { fill, range } from "lodash";
import { FC, memo } from "react";

const AvatarSkeleton: FC = memo(() => {
  return (
    <Box>
      <SkeletonCircle
        size="8"
        startColor="mauveDark.200"
        endColor="mauveDark.300"
      />
    </Box>
  );
});

export const ProfileUpdateSkeleton: FC = () => {
  return (
    <AvatarGroup max={8} size="sm" spacing={-2}>
      {range(0, 15)
        .fill(0)
        .map((v, k) => (
          <Box key={k}>
            <SkeletonCircle
              size="8"
              startColor="mauveDark.200"
              endColor="mauveDark.300"
            />
          </Box>
        ))}
    </AvatarGroup>
  );
};
