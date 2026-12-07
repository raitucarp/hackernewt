// Copy the desktop app's own icons into public/icons, so the site draws
// exactly the same glyphs (see components/ui/AppIcon.tsx). Runs before
// `next dev` and `next build`; public/icons is not committed.
import { cpSync, mkdirSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const from = join(here, "..", "..", "crates", "hackernewt", "assets", "icons");
const to = join(here, "..", "public", "icons");

mkdirSync(to, { recursive: true });
let count = 0;
for (const name of readdirSync(from)) {
  if (name.endsWith(".svg")) {
    cpSync(join(from, name), join(to, name));
    count += 1;
  }
}
console.log(`icons: copied ${count} app icons to public/icons`);
