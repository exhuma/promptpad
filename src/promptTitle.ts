/** First line of the raw text -- a deterministic placeholder title, per
 * spec v2 section 6's fallback. Never stored; recomputed when shown. */
export function promptTitle(text: string): string {
  return text.split("\n")[0]?.trim() || "Untitled";
}
