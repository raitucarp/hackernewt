import { Section } from "./Section";

// Each row: keys, how they combine ("+" held together, "/" either one), action.
const rows: [string[], "+" | "/", string][] = [
  [["J", "K"], "/", "Next / previous story or post"],
  [["Enter"], "+", "Open the thread"],
  [["O"], "+", "Open the link in your browser"],
  [["N", "P"], "/", "Next / previous page"],
  [["1", "6"], "/", "Top, New, Best, Ask, Show, Jobs"],
  [["Ctrl", "K"], "+", "Search stories, comments, people"],
  [["Esc"], "+", "Back"],
  [["Ctrl", "Shift", "L"], "+", "Dark / light theme"],
  [["Ctrl", ","], "+", "Settings"],
  [["Alt", "←"], "+", "Back, from anywhere"],
];

function Key({ label }: { label: string }) {
  return (
    <kbd className="inline-flex h-7 min-w-7 items-center justify-center rounded-md border border-b-2 border-edge bg-surface px-2 font-mono text-xs font-semibold text-fg">
      {label}
    </kbd>
  );
}

export function Shortcuts() {
  return (
    <Section
      id="shortcuts"
      eyebrow="Keyboard-first"
      title="Read the whole front page without touching the mouse."
      intro="Familiar keys from mail clients and code editors. They never fire while you're typing in a field. On macOS, ⌘ stands in for Ctrl."
    >
      <div className="grid gap-x-10 sm:grid-cols-2">
        {rows.map(([keys, join, action]) => (
          <div key={action} className="flex items-center justify-between gap-4 border-b border-hairline py-3.5">
            <span className="text-sm text-muted">{action}</span>
            <span className="flex shrink-0 items-center gap-1.5">
              {keys.map((k, i) => (
                <span key={k} className="flex items-center gap-1.5">
                  {i > 0 && <span className="text-xs text-subtle">{join}</span>}
                  <Key label={k} />
                </span>
              ))}
            </span>
          </div>
        ))}
      </div>
    </Section>
  );
}
