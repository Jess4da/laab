import basicEmoji from "./basicEmoji.json";
import type { EmojiPack, EmojiRef, PackEmoji } from "./types";

const ids = Array.from({ length: basicEmoji.count }, (_, i) => String(i + 1).padStart(3, "0"));
const altTexts = basicEmoji.altTexts as Record<string, string>;

/** The free pack bundled with LAAB; always first in the pickers. */
export const FREE_PACK: EmojiPack = {
  id: basicEmoji.productId,
  name: "อิโมจิ LINE",
  version: 1,
  animated: false,
  emojis: ids.map((id) => ({ id, name: altTexts[id] ?? "" })),
};

export const packTabUrl = (productId: string) =>
  `https://stickershop.line-scdn.net/sticonshop/v1/sticon/${productId}/android/tab_on.png`;

/** The free pack, then the bought ones without a duplicate of it. */
export const withFreePack = (owned: EmojiPack[] | undefined): EmojiPack[] => [
  FREE_PACK,
  ...(owned ?? []).filter((p) => p.id !== FREE_PACK.id),
];

export const emojiRef = (pack: EmojiPack, e: PackEmoji): EmojiRef => ({
  productId: pack.id,
  emojiId: e.id,
  version: pack.version,
  animated: pack.animated,
  name: e.name,
});

const RECENT_KEY = "laab.emojiRecent";
const RECENT_MAX = 35;

/** The recent list as stored: free-pack ids from older versions, refs now. */
export function parseRecentEmoji(raw: unknown): EmojiRef[] {
  if (!Array.isArray(raw)) return [];
  const out: EmojiRef[] = [];
  for (const x of raw) {
    if (typeof x === "string") {
      const e = FREE_PACK.emojis.find((e) => e.id === x);
      if (e) out.push(emojiRef(FREE_PACK, e));
    } else if (x && typeof x === "object") {
      const r = x as Record<string, unknown>;
      if (
        typeof r.productId === "string" &&
        r.productId !== "" &&
        typeof r.emojiId === "string" &&
        r.emojiId !== "" &&
        typeof r.version === "number" &&
        typeof r.animated === "boolean" &&
        typeof r.name === "string"
      )
        out.push({
          productId: r.productId,
          emojiId: r.emojiId,
          version: r.version,
          animated: r.animated,
          name: r.name,
        });
    }
  }
  return out.slice(0, RECENT_MAX);
}

export function readRecentEmoji(): EmojiRef[] {
  try {
    return parseRecentEmoji(JSON.parse(localStorage.getItem(RECENT_KEY) ?? "[]"));
  } catch {
    return [];
  }
}

export function rememberEmoji(ref: EmojiRef): EmojiRef[] {
  const key = (r: EmojiRef) => `${r.productId}:${r.emojiId}`;
  const next = [ref, ...readRecentEmoji().filter((r) => key(r) !== key(ref))].slice(0, RECENT_MAX);
  localStorage.setItem(RECENT_KEY, JSON.stringify(next));
  return next;
}
