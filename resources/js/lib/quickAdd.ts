import { GB } from 'chrono-node/en';
import { calendarDate } from '@/lib/dates';
import type { Priority } from '@/types/task';

/** A project or tag a token can name. */
export type QuickAddItem = { id: number; name: string; color: string | null };

/**
 * Text with a fixed meaning: the project or tag with `id`, picked from the autocomplete, or plain text without one.
 * It counts only while the name still has exactly this text there, as whole words.
 */
export type QuickAddPin = { from: number; text: string; id: number | null };

export type QuickAddDue = { due_at: string | null; due_on: string | null };

type TokenValue =
  | { kind: 'project'; item: QuickAddItem }
  | { kind: 'tag'; item: QuickAddItem }
  | { kind: 'priority'; priority: Priority }
  | { kind: 'date'; due: QuickAddDue };

/** A Quick-add token at `from`–`to` in the name. Only an active one sets a field and leaves the name. */
export type QuickAddToken = TokenValue & { from: number; to: number; active: boolean };

export type QuickAddKind = TokenValue['kind'];

type FoundToken = TokenValue & { from: number; to: number };

export type QuickAdd = {
  /** The name without its active tokens. */
  name: string;
  tokens: QuickAddToken[];
  project_id: number | null;
  tag_ids: number[];
  priority: Priority | null;
  due: QuickAddDue | null;
};

type QuickAddOptions = { projects: QuickAddItem[]; tags: QuickAddItem[]; pins?: QuickAddPin[]; now?: Date };

export const emptyQuickAdd: QuickAdd = {
  name: '',
  tokens: [],
  project_id: null,
  tag_ids: [],
  priority: null,
  due: null,
};

const priorityWords = new Map<string, Priority>([
  ['1', 'urgent'],
  ['2', 'high'],
  ['3', 'medium'],
  ['4', 'low'],
  ['urgent', 'urgent'],
  ['high', 'high'],
  ['medium', 'medium'],
  ['low', 'low'],
]);

/** Finds the Quick-add tokens in a new task's name and the fields they set. */
export function parseQuickAdd(
  text: string,
  { projects, tags, pins = [], now = new Date() }: QuickAddOptions,
): QuickAdd {
  const pinned = pins.filter((pin) => pinHolds(text, pin));
  const picked = pinned.flatMap((pin) => pickedToken(pin, projects, tags));
  const typedText = mask(
    text,
    pinned.map((pin) => ({ from: pin.from, to: pin.from + pin.text.length })),
  );
  const words = wordTokens(typedText, projects, tags);
  const dates = dateTokens(mask(typedText, words), now);
  const tokens = activate([...picked, ...words, ...dates].sort((a, b) => a.from - b.from));

  return { name: withoutActive(text, tokens), tokens, ...fields(tokens) };
}

export function pinHolds(text: string, pin: QuickAddPin): boolean {
  const to = pin.from + pin.text.length;

  return text.slice(pin.from, to) === pin.text && isWholeWord(text, pin.from, to);
}

function isWholeWord(text: string, from: number, to: number): boolean {
  const startsWord = from === 0 || /\s/.test(text[from - 1]!);
  const endsWord = to === text.length || /\s/.test(text[to]!);

  return startsWord && endsWord;
}

/** Blanks out ranges with a character no token uses, so the other positions stay the same. */
function mask(text: string, ranges: { from: number; to: number }[]): string {
  return ranges.reduce(
    (masked, { from, to }) => masked.slice(0, from) + '\uFFFC'.repeat(to - from) + masked.slice(to),
    text,
  );
}

function pickedToken(pin: QuickAddPin, projects: QuickAddItem[], tags: QuickAddItem[]): FoundToken[] {
  const kind = pin.text.startsWith('~') ? 'project' : 'tag';
  const items = kind === 'project' ? projects : tags;
  const item = items.find((candidate) => candidate.id === pin.id);

  return item ? [{ kind, item, from: pin.from, to: pin.from + pin.text.length }] : [];
}

function wordTokens(text: string, projects: QuickAddItem[], tags: QuickAddItem[]): FoundToken[] {
  return [...text.matchAll(/\S+/g)].flatMap((match) => {
    const value = wordValue(match[0], projects, tags);

    return value ? [{ ...value, from: match.index, to: match.index + match[0].length }] : [];
  });
}

function wordValue(word: string, projects: QuickAddItem[], tags: QuickAddItem[]): TokenValue | null {
  const value = word.slice(1).toLowerCase();
  const named = (item: QuickAddItem) => item.name.toLowerCase() === value;

  if (word.startsWith('~')) {
    const item = projects.find(named);
    return item ? { kind: 'project', item } : null;
  }
  if (word.startsWith('#')) {
    const item = tags.find(named);
    return item ? { kind: 'tag', item } : null;
  }

  const priority = word.startsWith('!') ? priorityWords.get(value) : undefined;
  return priority ? { kind: 'priority', priority } : null;
}

function dateTokens(text: string, now: Date): FoundToken[] {
  return GB.parse(text, now, { forwardDate: true })
    .map((result) => ({
      kind: 'date' as const,
      from: result.index,
      to: result.index + result.text.length,
      due: dueOf(result.start.date(), result.start.isCertain('hour')),
    }))
    .filter(({ from, to }) => isWholeWord(text, from, to));
}

function dueOf(date: Date, hasTime: boolean): QuickAddDue {
  if (!hasTime) {
    return { due_at: null, due_on: calendarDate(date).toString() };
  }

  const minute = new Date(date);
  minute.setSeconds(0, 0);
  return { due_at: minute.toISOString(), due_on: null };
}

/** Every tag counts; of the other kinds only the last token does. */
function activate(tokens: FoundToken[]): QuickAddToken[] {
  return tokens.map((token, index) => {
    const isLast = !tokens.slice(index + 1).some((later) => later.kind === token.kind);

    return { ...token, active: token.kind === 'tag' || isLast };
  });
}

function withoutActive(text: string, tokens: QuickAddToken[]): string {
  return tokens
    .filter((token) => token.active)
    .reduceRight((name, { from, to }) => name.slice(0, from) + name.slice(to), text)
    .replace(/\s+/g, ' ')
    .trim();
}

function fields(tokens: QuickAddToken[]): Omit<QuickAdd, 'name' | 'tokens'> {
  const set: Omit<QuickAdd, 'name' | 'tokens'> = { project_id: null, tag_ids: [], priority: null, due: null };

  for (const token of tokens.filter(({ active }) => active)) {
    if (token.kind === 'project') {
      set.project_id = token.item.id;
    } else if (token.kind === 'tag') {
      set.tag_ids = [...new Set([...set.tag_ids, token.item.id])];
    } else if (token.kind === 'priority') {
      set.priority = token.priority;
    } else {
      set.due = token.due;
    }
  }

  return set;
}
