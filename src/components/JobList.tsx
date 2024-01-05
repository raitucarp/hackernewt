"use client";

import { useJob, useJobList } from "@/hooks/use-jobs";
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

const Job: FC<{ jobId: number }> = ({ jobId }) => {
  const { job, loading, error } = useJob(jobId);

  if (loading || !job) return <div>...</div>;

  const jobTitleWithoutYC = job.title
    .replace(/\(YC(.*?)\)/gi, " ")
    .replace(/\s{2,}/gi, " ");

  const jobTitleWithoutParentheses = jobTitleWithoutYC.replace(
    /\((.*?)\)/gi,
    ""
  );

  const [, additionalInfo] = /\((.*?)\)/gi.exec(jobTitleWithoutYC) ?? [];
  const [YC, , season, year] = /\(YC\s((\w)(\d+))\)/.exec(job.title) ?? [];
  const url = job.url ? new URL(job.url) : null;
  const isRemote = job.title.match(/remote/gi);

  return (
    <VStack
      w="100%"
      alignItems="start"
      spacing={2}
      className="job-wrapper"
      id={`job-${job.id}`}
    >
      <HStack w="100%" alignItems="center" position="relative">
        <UserAvatarLink username={job?.by} size="sm" />
        <VStack alignItems="start" spacing={0}>
          <Text fontSize="xs" as="span" color="sage.300" fontWeight="600">
            {job.by}
          </Text>
          <Text fontSize="xs" as="span" color="slate.500">
            {timeAgo(job.time)}
          </Text>
        </VStack>
        <Badge
          position="absolute"
          right="0"
          top="0"
          fontSize="xs"
          colorScheme="mauve"
        >
          #{job.id}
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
        href={url ? url?.toString() : `#${job.id}`}
      >
        apply job
      </Button>
    </VStack>
  );
};

export const JobList = () => {
  const { error, jobIds, loading } = useJobList();
  return (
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
      {loading && "."}
      {jobIds &&
        jobIds.map((jobId) => <Job key={`job-${jobId}`} jobId={jobId} />)}
    </VStack>
  );
};
