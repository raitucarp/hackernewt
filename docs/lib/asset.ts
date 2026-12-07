// A file under public/, with the GitHub Pages prefix when there is one.
export function asset(path: string): string {
  return `${process.env.NEXT_PUBLIC_BASE_PATH ?? ""}${path}`;
}
