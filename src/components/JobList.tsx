"use client";

import { Job, useJob, useJobList } from "@/hooks/use-jobs";
import {
  Badge,
  Button,
  HStack,
  Heading,
  StackDivider,
  Tag,
  TagLabel,
  TagLeftIcon,
  Text,
  VStack,
} from "@chakra-ui/react";
import { FC } from "react";
import { UserAvatarLink } from "./UserAvatar";
import { timeAgo } from "@/utils/time";
import {
  FaCalendar,
  FaGlobe,
  FaGlobeAmericas,
  FaSnowflake,
  FaSun,
} from "react-icons/fa";
import { DataLoader } from "./DataLoader";
import { JobListLoader, JobSkeleton } from "./Loader/JobListSkeleton";

const JobLoader: FC<{ jobId: number }> = ({ jobId }) => {
  const { job, loading, error } = useJob(jobId);

  return (
    <DataLoader
      data={job}
      isLoading={loading}
      error={error}
      onLoading={<JobSkeleton />}
      onError={<>error</>}
    >
      <Job {...job!} />
    </DataLoader>
  );
};

const Job: FC<Job> = ({ time, title, by, id, url: $url }) => {
  const jobTitleWithoutYC = title
    .replace(/\(YC(.*?)\)/gi, " ")
    .replace(/\s{2,}/gi, " ");

  const jobTitleWithoutParentheses = jobTitleWithoutYC.replace(
    /\((.*?)\)/gi,
    ""
  );

  const [, additionalInfo] = /\((.*?)\)/gi.exec(jobTitleWithoutYC) ?? [];
  const [YC, , season, year] = /\(YC\s((\w)(\d+))\)/.exec(title) ?? [];
  const url = $url ? new URL($url) : null;
  const isRemote = title.match(/remote/gi);

  return (
    <VStack
      w="100%"
      alignItems="start"
      spacing={2}
      className="job-wrapper"
      id={`job-${id}`}
    >
      <HStack w="100%" alignItems="center" position="relative">
        <UserAvatarLink username={by} size="sm" />
        <VStack alignItems="start" spacing={0}>
          <Text fontSize="xs" as="span" color="sage.300" fontWeight="600">
            {by}
          </Text>
          <Text fontSize="xs" as="span" color="slate.500">
            {timeAgo(time)}
          </Text>
        </VStack>
        <Badge
          position="absolute"
          right="0"
          top="0"
          fontSize="xs"
          colorScheme="mauve"
        >
          #{id}
        </Badge>
      </HStack>
      <Heading fontSize="sm" fontWeight={600}>
        {jobTitleWithoutParentheses}
      </Heading>
      {additionalInfo && (
        <Text fontSize="sm" color="sage.400">
          {additionalInfo}
        </Text>
      )}

      <HStack flexWrap="wrap">
        {YC && (
          <Tag colorScheme="orange" size="sm">
            YC
          </Tag>
        )}
        {season && (
          <Tag size="sm" colorScheme={season === "S" ? "yellow" : "blue"}>
            <TagLeftIcon as={season === "S" ? FaSun : FaSnowflake} />
            <TagLabel>{season === "S" ? "Summer" : "Winter"}</TagLabel>
          </Tag>
        )}
        {year && (
          <Tag size="sm">
            <TagLeftIcon as={FaCalendar} />
            <TagLabel>20{year}</TagLabel>
          </Tag>
        )}
        {isRemote && (
          <Tag size="sm" colorScheme="blue">
            <TagLeftIcon as={FaGlobeAmericas} />
            <TagLabel>remote</TagLabel>
          </Tag>
        )}
        {url && (
          <Tag size="sm" colorScheme="jade">
            <TagLeftIcon as={FaGlobe} />
            <TagLabel>{url.host.replace(/www\./gi, "")}</TagLabel>
          </Tag>
        )}
      </HStack>

      <Button
        alignSelf="center"
        w="100%"
        colorScheme="gray"
        size="sm"
        as="a"
        target="_blank"
        href={url ? url?.toString() : `#${id}`}
      >
        apply job
      </Button>
    </VStack>
  );
};

export const JobList = () => {
  const { error, jobIds, loading } = useJobList();
  return (
    <DataLoader
      isLoading={loading}
      error={error}
      onLoading={<JobListLoader />}
      onError={<>error</>}
      data={jobIds}
    >
      <VStack
        alignItems="start"
        overflow="hidden"
        overflowY="scroll"
        wordBreak="break-word"
        flex={1}
        p={2}
        w="100%"
        divider={<StackDivider borderColor="slateDark.300" />}
        _hover={{
          ".job-wrapper:not(:hover)": {
            filter: "blur(3px) saturate(0) grayscale(100%) opacity(20%)",
          },
        }}
      >
        {jobIds?.map((jobId) => (
          <JobLoader key={`job-${jobId}`} jobId={jobId} />
        ))}
      </VStack>
    </DataLoader>
  );
};
