import { database } from "@/adapters/firebase";
import { ref } from "firebase/database";
import { useListVals, useObjectVal } from "react-firebase-hooks/database";
import { ItemProps } from "./use-item";

export const useJobList = () => {
  const [jobIds, loading, error] = useListVals<number>(
    ref(database, "/v0/jobstories")
  );

  return { jobIds, loading, error };
};

export type Job = ItemProps & {
  type: "job";
  title: string;
  url?: string;
};

export const useJob = (jobId: number) => {
  const [job, loading, error] = useObjectVal<Job>(
    ref(database, `/v0/item/${jobId}`)
  );

  return { job, loading, error };
};
