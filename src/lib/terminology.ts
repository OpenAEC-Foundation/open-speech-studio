// The vocabulary comes from the same JSON used by speech-core. Unicode word
// boundaries prevent a brand correction from changing part of another word.
export interface AecTerm { canonical: string; aliases: string[]; case_sensitive?: boolean }
const escapeRegex = (value: string) => value.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
export function normalizeAec(text: string, terms: AecTerm[]): string {
  const entries = terms.flatMap(term => [
    { source: term.canonical, target: term.canonical, exact: term.case_sensitive ?? false },
    ...term.aliases.map(alias => ({ source: alias, target: term.canonical, exact: false })),
  ]).sort((a,b) => b.source.length - a.source.length);
  const patterns = entries.map((entry,i) => `(?<t${i}>${entry.source.split(/\s+/).map(escapeRegex).join("\\s+")})`);
  const regex = new RegExp(`(?<![\\p{L}\\p{N}_])(?:${patterns.join("|")})(?![\\p{L}\\p{N}_])`, "giu");
  return text.replace(regex, (...args) => {
    const groups = args[args.length - 1] as Record<string, string | undefined>;
    const index = entries.findIndex((_, i) => groups[`t${i}`] !== undefined);
    const entry = entries[index];
    const matched = args[0] as string;
    return entry.exact && matched !== entry.source ? matched : entry.target;
  });
}
export function replaceDictionary(text: string, words: Record<string, string | null>): string {
  let result = text;
  for (const [word, replacement] of Object.entries(words).sort(([a],[b]) => b.length-a.length || a.localeCompare(b))) {
    if (!word || replacement == null) continue;
    const regex = new RegExp(`(?<![\\p{L}\\p{N}_])${escapeRegex(word)}(?![\\p{L}\\p{N}_])`, "giu");
    result = result.replace(regex, () => replacement);
  }
  return result;
}
