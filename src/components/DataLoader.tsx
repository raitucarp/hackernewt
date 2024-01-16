"use client";

import { FC, ReactNode, cloneElement } from "react";
import { match, P } from "ts-pattern";

export type DataLoaderProps<T> = {
  onLoading: ReactNode;
  onError?: ReactNode;
  children: ReactNode;
  filter?: ((v: T) => boolean)[];

  isLoading: boolean;
  error: Error | undefined;
  data: T | undefined;
};

export const DataLoader = <T = any,>({
  children,
  data,
  onError,
  isLoading,
  onLoading,
  error,
  filter,
}: DataLoaderProps<T>) => {
  return match({ data, isLoading, error })
    .with({ isLoading: true }, () => onLoading)
    .with({ error: P.not(P.nullish) }, () => onError)
    .otherwise(({ data }) => {
      const comp = match(data)
        .when(
          (data): data is undefined => typeof data === "undefined",
          (data) => null
        )
        .when(
          (data) => (!filter ? false : filter.some((v) => v(data))),
          (data) => null
        )
        .otherwise(() => children);

      return comp;
    });
};
