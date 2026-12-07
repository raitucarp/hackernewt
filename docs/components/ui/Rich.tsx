import Link from "next/link";
import type { ReactNode } from "react";

// Docs text with **bold**, `code` and [links](/docs/x/), and nothing else, so
// content files stay plain strings. Links starting with "/" stay in the site.
export function Rich({ text }: { text: string }) {
  const parts: ReactNode[] = [];
  const pattern = /(\*\*[^*]+\*\*|`[^`]+`|\[[^\]]+\]\([^)]+\))/g;
  let last = 0;
  for (const match of text.matchAll(pattern)) {
    const at = match.index ?? 0;
    if (at > last) parts.push(text.slice(last, at));
    const token = match[0];
    if (token.startsWith("**")) {
      parts.push(<strong key={at}>{token.slice(2, -2)}</strong>);
    } else if (token.startsWith("`")) {
      parts.push(<code key={at}>{token.slice(1, -1)}</code>);
    } else {
      const [, label, href] = /^\[([^\]]+)\]\(([^)]+)\)$/.exec(token) ?? [];
      parts.push(
        href.startsWith("/") ? (
          <Link key={at} href={href}>
            {label}
          </Link>
        ) : (
          <a key={at} href={href}>
            {label}
          </a>
        ),
      );
    }
    last = at + token.length;
  }
  if (last < text.length) parts.push(text.slice(last));
  return <>{parts}</>;
}
