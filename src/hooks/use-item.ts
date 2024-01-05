import { database } from "@/adapters/firebase";
import { onValue, ref } from "firebase/database";
import { useObjectVal } from "react-firebase-hooks/database";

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
  const [item, loading, error] = useObjectVal<T>(
    ref(database, `/v0/item/${itemId}`)
  );

  return { item, loading, error };
};

export const useStory = (storyId: number) => {
  const { item: story, loading, error } = useItem<Story>(storyId);

  return { story, error, loading };
};

export const useComment = (commentId: number) => {
  const { item: comment, loading, error } = useItem<Comment>(commentId);

  return { comment, loading, error };
};

export const useStoryTitle = (storyId: number) => {
  const [title, loading, error] = useObjectVal<string>(
    ref(database, `/v0/item/${storyId}/title`)
  );

  return { title, loading, error };
};
