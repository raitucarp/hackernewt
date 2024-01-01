import { database } from "@/adapters/firebase";
import { ref, onValue } from "firebase/database";
import useSWRSubscription, { SWRSubscriptionOptions } from "swr/subscription";

export const useAboutUser = (username: string) => {
  const { data, error } = useSWRSubscription(
    [username],
    ([$username], { next }: SWRSubscriptionOptions<any, Error>) => {
      const path = `/v0/user/${$username}`;
      const $ref = ref(database, path);
      const unsubs = onValue($ref, (snapshot) => {
        next(null, snapshot.val());
      });

      return unsubs;
    }
  );

  return { data, error };
};
