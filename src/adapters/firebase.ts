import { initializeApp } from "firebase/app";
import { getDatabase, ref, onValue } from "firebase/database";

const firebaseConfig = {
  databaseURL: "https://hacker-news.firebaseio.com",
};

const app = initializeApp(firebaseConfig);
export const database = getDatabase(app);
