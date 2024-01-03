import { database } from "@/adapters/firebase";
import { onValue, ref } from "firebase/database";
import useSWRSubscription, { SWRSubscriptionOptions } from "swr/subscription";

export type ItemProps = {
  by: string;
  dead: boolean;
  deleted: boolean;
  id: number;
  kids: number[];
  time: number;
  text?: string;
};

export type Story = ItemProps & {
  descendants: number;
  score: number;
  title: string;
  type: "story";
  url?: string;
};

export type Comment = ItemProps & {
  parent: number;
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
