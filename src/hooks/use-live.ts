import { database } from "@/adapters/firebase";
import { ref, onValue } from "firebase/database";
import useSWRSubscription, { SWRSubscriptionOptions } from "swr/subscription";
export type LiveUpdateKind = "profiles" | "items";
export type LiveUpdateData<T extends string> = T extends "profiles"
  ? string[]
  : number[];

export const useLiveUpdates = (kind: LiveUpdateKind) => {
  const { data, error } = useSWRSubscription(
    [kind],
    (
      [$path],
      { next }: SWRSubscriptionOptions<LiveUpdateData<typeof kind>, Error>
    ) => {
      const path = `/v0/updates/${$path}`;
      const $ref = ref(database, path);
      const unsubs = onValue($ref, (snapshot) => {
        next(null, snapshot.val());
      });

      return unsubs;
    }
  );

  return { data, error };
};
