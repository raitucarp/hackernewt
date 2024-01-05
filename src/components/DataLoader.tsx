"use client";

import { FC, ReactNode, cloneElement } from "react";
import { match, P } from "ts-pattern";

export type DataLoaderProps<T> = {
  onLoading: ReactNode;
  onError?: ReactNode;
  children: ReactNode;

  isLoading: boolean;
  error: Error | undefined;
  data?: T;
};

export const DataLoader = <T = any,>({
  children,
  data,
  onError,
  isLoading,
  onLoading,
  error,
}: DataLoaderProps<T>) => {
  return match({ data, isLoading, error })
    .with({ isLoading: true }, () => onLoading)
    .with({ error: P.not(P.nullish) }, () => onError)
    .with({ data: P.nullish }, () => null)
    .otherwise(({ data }) => children);
};
