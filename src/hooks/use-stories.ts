import { database } from "@/adapters/firebase";
import { onValue, ref } from "firebase/database";
import useSWRSubscription from "swr/subscription";
import type { SWRSubscriptionOptions } from "swr/subscription";

export type StoryKind = "new" | "top" | "best" | "ask" | "job";
export const useStories = (kind: StoryKind) => {
  const { data, error } = useSWRSubscription(
    [kind],
    ([kind], { next }: SWRSubscriptionOptions<number[], Error>) => {
      const path = `/v0/${kind}stories`;
      const $ref = ref(database, path);
      const unsubs = onValue($ref, (snapshot) => {
        next(null, snapshot.val());
      });

      return unsubs;
    }
  );

  return { data, error };
};
