import { database } from "@/adapters/firebase";
import { ref, onValue } from "firebase/database";
import { useListVals } from "react-firebase-hooks/database";
export type LiveUpdateKind = "profiles" | "items";
export type LiveUpdateData<T extends string> = T extends "profiles"
  ? string[]
  : number[];

export const useUpdatedProfiles = () => {
  const [profiles, loading, error] = useListVals<string>(
    ref(database, "/v0/updates/profiles")
  );

  return { profiles, loading, error };
};


export const useLiveItems = () => {
  const [items, loading, error] = useListVals<number>(
    ref(database, "/v0/updates/items")
  );

  return { items, loading, error };
};
