import { readFileSync } from "node:fs";
import { join } from "node:path";

import { ImageResponse } from "next/og";
import sharp from "sharp";

import { site } from "@/lib/site";

// The share card that link previews show (Open Graph and X): 1200×630, the
// size every network crops to the same way. Drawn at build time.
export const ogSize = { width: 1200, height: 630 };

const EMBER = "#f76b2a";
const ROSE = "#f43f6e";
const LAGOON = "#2dd4bf";
const TEXT = "#ecedf0";
const MUTED = "#a3a7b3";

function dataUrl(file: string, type: string): string {
  return `data:${type};base64,${readFileSync(join(process.cwd(), "public", file)).toString("base64")}`;
}

type Card = {
  /** Small line above the title, e.g. "Docs · Reading". */
  eyebrow: string;
  title: string;
  /** One or two sentences under the title. */
  text: string;
  /** A screenshot under public/ shown on the right, e.g. `shots/feed.webp`. */
  shot?: string;
};

/** A screenshot as a JPEG data URL; the card renderer cannot read WebP. */
async function shotUrl(file: string): Promise<string> {
  const jpeg = await sharp(join(process.cwd(), "public", file)).resize({ width: 1140 }).jpeg({ quality: 84 }).toBuffer();
  return `data:image/jpeg;base64,${jpeg.toString("base64")}`;
}

export async function ogCard({ eyebrow, title, text: line, shot }: Card): Promise<ImageResponse> {
  const logo = dataUrl("logo.svg", "image/svg+xml");
  const picture = shot ? await shotUrl(shot) : undefined;
  const long = title.length > 38;
  // Glyphs the built-in font lacks would be fetched from the network.
  const text = line.replace(/⌘/g, "Cmd");
  return new ImageResponse(
    (
      <div
        style={{
          width: "100%",
          height: "100%",
          display: "flex",
          position: "relative",
          backgroundColor: "#0b0c10",
          backgroundImage: `radial-gradient(circle at 12% 0%, rgba(247,107,42,0.42), transparent 46%), radial-gradient(circle at 100% 100%, rgba(45,212,191,0.22), transparent 50%), radial-gradient(circle at 70% 10%, rgba(139,124,246,0.2), transparent 40%)`,
          color: TEXT,
          fontFamily: "sans-serif",
        }}
      >
        <div style={{ display: "flex", flexDirection: "column", justifyContent: "space-between", padding: "64px 0 56px 72px", width: picture ? 640 : 1056 }}>
          <div style={{ display: "flex", alignItems: "center", gap: 18 }}>
            {/* eslint-disable-next-line @next/next/no-img-element */}
            <img src={logo} width={64} height={64} alt="" />
            <div style={{ display: "flex", fontSize: 34, fontWeight: 800, letterSpacing: -0.5 }}>{site.name}</div>
          </div>
          <div style={{ display: "flex", flexDirection: "column", gap: 22 }}>
            <div style={{ display: "flex", fontSize: 22, fontWeight: 700, letterSpacing: 3, textTransform: "uppercase", color: EMBER }}>{eyebrow}</div>
            <div style={{ display: "flex", fontSize: long ? 54 : 66, fontWeight: 800, lineHeight: 1.08, letterSpacing: -1.5 }}>{title}</div>
            <div style={{ display: "flex", fontSize: 26, lineHeight: 1.4, color: MUTED }}>{text}</div>
          </div>
          <div style={{ display: "flex", alignItems: "center", gap: 14, fontSize: 22, color: MUTED }}>
            <div style={{ display: "flex", width: 12, height: 12, borderRadius: 6, backgroundColor: LAGOON }} />
            {new URL(site.url).host}
            <div style={{ display: "flex", marginLeft: 10, padding: "6px 16px", borderRadius: 999, backgroundImage: `linear-gradient(90deg, ${EMBER}, ${ROSE})`, color: "#fff", fontWeight: 700 }}>
              Free & open source
            </div>
          </div>
        </div>
        {picture && (
          <div style={{ display: "flex", position: "absolute", left: 690, top: 96, width: 760, height: 470, borderRadius: 22, overflow: "hidden", border: "2px solid rgba(247,107,42,0.55)", boxShadow: "0 30px 80px rgba(0,0,0,0.6)" }}>
            {/* eslint-disable-next-line @next/next/no-img-element */}
            <img src={picture} width={760} height={472} alt="" style={{ objectFit: "cover", objectPosition: "left top" }} />
          </div>
        )}
      </div>
    ),
    ogSize,
  );
}
