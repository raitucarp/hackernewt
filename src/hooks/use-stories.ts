import { database } from "@/adapters/firebase";
import { onValue, ref } from "firebase/database";
import { useListVals } from "react-firebase-hooks/database";

export type StoryKind = "new" | "top" | "best" | "ask" | "show" | "job";
export const storyKind: StoryKind[] = [
  "new",
  "top",
  "best",
  "ask",
  "show",
  "job",
];
export const useStories = (kind: StoryKind) => {
  const [stories, loading, error] = useListVals<number>(
    ref(database, `/v0/${kind}stories`)
  );

  return { stories, loading, error };
};
