import { promptTitle } from "./promptTitle";

/** A short piece of text around a match, split so that the match can be
 * highlighted without building HTML from the user's text. */
export interface Excerpt {
  before: string;
  match: string;
  after: string;
}

export interface SearchHit<T> {
  item: T;
  title: string;
  excerpt: Excerpt;
}

/** Characters of context shown on each side of the match. */
const CONTEXT = 40;

function oneLine(text: string): string {
  return text.replace(/\s+/g, " ");
}

/** The piece of *text* around the first case-insensitive occurrence of
 * *query*, or null if it does not occur. */
export function excerptAround(text: string, query: string): Excerpt | null {
  const start = text.toLowerCase().indexOf(query.toLowerCase());
  if (start === -1) return null;
  const end = start + query.length;
  const from = Math.max(0, start - CONTEXT);
  const to = Math.min(text.length, end + CONTEXT);
  return {
    before: (from > 0 ? "…" : "") + oneLine(text.slice(from, start)).trimStart(),
    match: oneLine(text.slice(start, end)),
    after: oneLine(text.slice(end, to)).trimEnd() + (to < text.length ? "…" : ""),
  };
}

/**
 * Search: a plain substring scan, no index, since a scratchpad holds few
 * prompts. An item matches when its text or its placeholder title contains
 * *query*, ignoring case. Keeps the order of *items*; an empty query
 * matches nothing.
 */
export function searchPrompts<T>(
  items: T[],
  textOf: (item: T) => string,
  query: string,
): SearchHit<T>[] {
  if (!query.trim()) return [];
  return items.flatMap((item) => {
    const text = textOf(item);
    const title = promptTitle(text);
    // The title is the first line, so it only matches alone for "Untitled".
    const excerpt = excerptAround(text, query) ?? excerptAround(title, query);
    return excerpt ? [{ item, title, excerpt }] : [];
  });
}
