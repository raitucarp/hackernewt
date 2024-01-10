import { database } from "@/adapters/firebase";
import { ref } from "firebase/database";
import { useObjectVal } from "react-firebase-hooks/database";

export type User = {
  id: string;
  created: number;
  karma: number;
  delay?: number;
  about: string;
  submitted: number[];
};
export const useAboutUser = (username: string) => {
  const [user, loading, error] = useObjectVal<User>(
    ref(database, `/v0/user/${username}`)
  );

  return { user, loading, error };
};
