"server-only";

import metascraper, { Metadata, Metascraper } from "metascraper";
import metascraperAuthor from "metascraper-author";
import metascraperDate from "metascraper-date";
import metascraperDescription from "metascraper-description";
import metascraperImage from "metascraper-image";
import metascraperLang from "metascraper-lang";
import metascraperLogo from "metascraper-logo";
import metascraperLogoFavicon from "metascraper-logo-favicon";
import metascraperManifest from "metascraper-manifest";
import metascraperPublisher from "metascraper-publisher";
import metascraperReadability from "metascraper-readability";
import metascraperTitle from "metascraper-title";
import metascraperTwitter from "metascraper-twitter";
import metascraperUrl from "metascraper-url";
import metascraperVideo from "metascraper-video";
// import metascraperYoutube from "metascraper-youtube";
import Redis from "ioredis";

const redisClient = new Redis(process.env.REDIS_CONNECTION_URL!);

const getContent = async (url: string): Promise<string | undefined> => {
  try {
    const contentUrl = `${process.env.BROWSERLESS_ENDPOINT}/content?timeout=100000`;
    const resp = await fetch(contentUrl, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
      },
      body: JSON.stringify({
        url,
        setJavaScriptEnabled: true,
        userAgent:
          "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
        gotoOptions: {
          waitUntil: "networkidle0",
        },
      }),
    });
    const html = await resp.text();

    return html;
  } catch (err) {
    return;
  }
};

const getMetaData = metascraper([
  metascraperAuthor(),
  metascraperDate(),
  metascraperDescription(),
  metascraperImage(),
  metascraperLang(),
  metascraperLogo(),
  metascraperLogoFavicon(),
  metascraperManifest(),
  metascraperPublisher(),
  metascraperReadability(),
  metascraperTitle(),
  metascraperTwitter(),
  metascraperUrl(),
  metascraperVideo(),
  // metascraperYoutube(),
]);

export const dynamic = "force-dynamic";

const makeUrlRedisKey = (url: string) => {
  const $url = new URL(url);
  return url
    .replace(new RegExp(`^${$url.protocol}//`, "gi"), "")
    .replaceAll("/", ":");
};

const getMetadataCache = async (url: string): Promise<Metadata | undefined> => {
  const urlRedisKey = makeUrlRedisKey(url);

  const isExist = await redisClient.exists(urlRedisKey);
  if (isExist === 0) return;

  const metadata = await redisClient.hgetall(urlRedisKey);
  return metadata as Metadata;
};

const saveMetadataCache = async (
  url: string,
  metadata: Metadata
): Promise<any> => {
  const urlRedisKey = makeUrlRedisKey(url);

  await redisClient.hmset(urlRedisKey, metadata);
};

export async function GET(request: Request) {
  try {
    const { searchParams: reqSearchParams } = new URL(request.url);

    if (!reqSearchParams.has("url")) {
      return Response.json({ message: "No URL" }, { status: 400 });
    }
    const url = reqSearchParams.get("url")!;

    const metadataCache = await getMetadataCache(url);
    if (metadataCache) return Response.json(metadataCache);

    const html = await getContent(url);
    if (!html) return Response.json({ message: "No HTML" });

    const metadata = await getMetaData({ url, html });
    await saveMetadataCache(url, metadata);
    return Response.json(metadata);
  } catch (error: any) {
    console.error(error.message);
    return Response.json({ message: "Something error" }, { status: 400 });
  }
}
