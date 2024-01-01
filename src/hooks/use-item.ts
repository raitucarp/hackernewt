import { database } from "@/adapters/firebase";
import { onValue, ref } from "firebase/database";
import useSWRSubscription, { SWRSubscriptionOptions } from "swr/subscription";

export type Story = {
  by: string;
  descendants: number;
  id: number;
  kids: number[];
  score: number;
  time: number;
  title: string;
  type: "story";
  url: string;
};

export type Comment = {
  by: string;
  id: number;
  kids: number[];
  parent: number;
  text: string;
  time: number;
  type: "comment";
};

export type Item = Story | Comment;

export const useItem = <T extends Item>(itemId: number) => {
  const { data, error } = useSWRSubscription(
    [itemId],
    ([itemId], { next }: SWRSubscriptionOptions<T, Error>) => {
      const path = `/v0/item/${itemId}`;
      const $ref = ref(database, path);
      const unsubs = onValue($ref, (snapshot) => {
        next(null, snapshot.val());
      });

      return () => unsubs();
    }
  );

  return { data, error };
};

export const useStory = (storyId: number) => {
  const { data, error } = useItem<Story>(storyId);

  return { data, error };
};

export const useComment = (commentId: number) => {
  const { data, error } = useItem<Comment>(commentId);

  return { data, error };
};
