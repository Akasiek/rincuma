import { shift } from '@floating-ui/dom';
import { Placeholder, UndoRedo } from '@tiptap/extensions';
import { Fragment, Slice, type Node as DocumentNode, type Schema } from '@tiptap/pm/model';
import { Plugin, PluginKey, type EditorState } from '@tiptap/pm/state';
import { Decoration, DecorationSet, type EditorView } from '@tiptap/pm/view';
import { exitSuggestion, Suggestion, type SuggestionOptions } from '@tiptap/suggestion';
import { Extension, Mark, Node, type JSONContent } from '@tiptap/vue-3';
import { priorities } from '@/lib/priorities';
import {
  emptyQuickAdd,
  parseQuickAdd,
  pinHolds,
  type QuickAdd,
  type QuickAddItem,
  type QuickAddKind,
  type QuickAddPin,
  type QuickAddToken,
} from '@/lib/quickAdd';

export type QuickAddTrigger = '~' | '#';

/** Tiptap's core editor, which the Vue one extends. */
type Editor = SuggestionOptions['editor'];

type QuickAddEditorOptions = {
  placeholder: string;
  /** Read on every parse, so the editor follows changes to projects and tags. */
  items: () => { projects: QuickAddItem[]; tags: QuickAddItem[] };
  /** Shows the autocomplete list for a trigger. */
  renderSuggestions: (trigger: QuickAddTrigger) => SuggestionOptions<QuickAddItem, QuickAddItem>['render'];
};

const quickAddKey = new PluginKey<QuickAdd>('quickAdd');
const suggestionKeys = { '~': new PluginKey('projectSuggestion'), '#': new PluginKey('tagSuggestion') };

/** Positions in the one-paragraph document are one past the offsets in its text. */
const textStart = 1;

const SingleLineDocument = Node.create({ name: 'doc', topNode: true, content: 'paragraph' });

const Paragraph = Node.create({
  name: 'paragraph',
  content: 'text*',
  parseHTML: () => [{ tag: 'p' }],
  renderHTML: () => ['p', 0],
});

const Text = Node.create({ name: 'text' });

/** Carries a `QuickAddPin` with its text through edits and undo. */
const Pin = Mark.create({
  name: 'pin',
  inclusive: false,
  addAttributes: () => ({ text: { rendered: false }, id: { default: null, rendered: false } }),
  renderHTML: () => ['span', 0],
});

/** A one-line editor for a new task's name that highlights Quick-add tokens and completes `~` and `#`. */
export function quickAddExtensions({ placeholder, items, renderSuggestions }: QuickAddEditorOptions) {
  const suggestion = (editor: Editor, trigger: QuickAddTrigger) =>
    Suggestion<QuickAddItem, QuickAddItem>({
      editor,
      char: trigger,
      pluginKey: suggestionKeys[trigger],
      allow: ({ state, range }) => canSuggest(state.doc, range),
      command: ({ range, props }) => insertItem(editor, range, `${trigger}${props.name}`, props.id),
      render: renderSuggestions(trigger),
      // Keeps a wide list on a phone's screen.
      floatingUi: { middleware: [shift({ padding: 8 })] },
    });

  const QuickAddTokens = Extension.create({
    name: 'quickAddTokens',
    // The autocomplete comes first, so Enter picks from an open list before it submits.
    addProseMirrorPlugins() {
      return [suggestion(this.editor, '~'), suggestion(this.editor, '#'), tokenPlugin(items)];
    },
  });

  return [SingleLineDocument, Paragraph, Text, Pin, UndoRedo, Placeholder.configure({ placeholder }), QuickAddTokens];
}

export function nameDocument(text: string): JSONContent {
  return { type: 'doc', content: [{ type: 'paragraph', content: text ? [{ type: 'text', text }] : [] }] };
}

export function quickAddOf(editor: Editor): QuickAdd {
  return tokensIn(editor.state);
}

/** Parses the name again, after the projects or tags changed. */
export function refreshQuickAdd(editor: Editor) {
  editor.view.dispatch(editor.state.tr.setMeta(quickAddKey, true));
}

export function closeSuggestions(editor: Editor) {
  Object.values(suggestionKeys)
    .filter((key) => key.getState(editor.state)?.active)
    .forEach((key) => exitSuggestion(editor.view, key));
}

/**
 * Removes the active tokens of a kind from the name, for a field that was changed by hand. Earlier tokens become
 * plain text, so they don't take over. Tags in `keptTagIds` stay.
 */
export function dropTokens(editor: Editor, kind: QuickAddKind, keptTagIds: number[] = []) {
  const { state, view } = editor;
  const isKept = (token: QuickAddToken) => token.kind === 'tag' && keptTagIds.includes(token.item.id);
  const dropped = tokensIn(state).tokens.filter((token) => token.kind === kind && !isKept(token));
  const text = state.doc.textContent;
  const tr = state.tr;

  // From the end, so the earlier positions stay valid.
  for (const token of dropped.reverse()) {
    if (token.active) {
      const spaceAfter = text[token.to] === ' ' ? 1 : 0;
      tr.delete(token.from + textStart, token.to + textStart + spaceAfter);
    } else {
      tr.addMark(token.from + textStart, token.to + textStart, plainPin(state, token));
    }
  }

  view.dispatch(tr);
}

function tokensIn(state: EditorState): QuickAdd {
  return quickAddKey.getState(state) ?? emptyQuickAdd;
}

function tokenPlugin(items: QuickAddEditorOptions['items']) {
  const parse = (doc: DocumentNode) => parseQuickAdd(doc.textContent, { ...items(), pins: pinsIn(doc) });

  return new Plugin<QuickAdd>({
    key: quickAddKey,
    state: {
      init: (_, state) => parse(state.doc),
      apply: (tr, current) => (tr.docChanged || tr.getMeta(quickAddKey) ? parse(tr.doc) : current),
    },
    props: {
      decorations: (state) => DecorationSet.create(state.doc, activeTokens(state).map(highlight)),
      handleClick: makeClickedTokenPlain,
      handleKeyDown: handleKey,
      transformPasted: (slice, view) => oneLine(slice, view.state.schema),
    },
  });
}

function activeTokens(state: EditorState): QuickAddToken[] {
  return tokensIn(state).tokens.filter((token) => token.active);
}

function pinsIn(doc: DocumentNode): QuickAddPin[] {
  const pins: QuickAddPin[] = [];
  doc.firstChild?.forEach((node, offset) => {
    const mark = node.marks.find(({ type }) => type.name === Pin.name);
    if (mark) {
      pins.push({ from: offset, text: mark.attrs.text, id: mark.attrs.id });
    }
  });

  return pins;
}

/** Suggests only at the end of a word that isn't a picked or dismissed token already. */
function canSuggest(doc: DocumentNode, range: { from: number; to: number }): boolean {
  const text = doc.textContent;
  const isPinned = pinsIn(doc).some((pin) => pin.from === range.from - textStart && pinHolds(text, pin));
  const insideWord = /^\S/.test(text.slice(range.to - textStart));

  return !isPinned && !insideWord;
}

function plainPin(state: EditorState, token: QuickAddToken) {
  return state.schema.mark(Pin.name, { text: state.doc.textContent.slice(token.from, token.to), id: null });
}

function insertItem(editor: Editor, range: { from: number; to: number }, text: string, id: number) {
  const { schema, tr } = editor.state;
  const token = schema.text(text, [schema.mark(Pin.name, { text, id })]);
  editor.view.dispatch(tr.replaceWith(range.from, range.to, [token, schema.text(' ')]).scrollIntoView());
}

function highlight(token: QuickAddToken): Decoration {
  const { color, style } = tokenTone(token);

  return Decoration.inline(token.from + textStart, token.to + textStart, {
    class: `quick-add-token cursor-pointer rounded-sm ${color}`,
    title: 'Click to keep as plain text',
    ...(style && { style }),
  });
}

/** The same colours as the token's chip. */
function tokenTone(token: QuickAddToken): { color: string; style?: string } {
  if (token.kind === 'priority') {
    return { color: priorities[token.priority].color };
  }
  if (token.kind === 'date') {
    return { color: 'text-light-gold dark:text-dark-gold' };
  }

  const color =
    token.kind === 'project' ? 'text-light-iris dark:text-dark-iris' : 'text-light-foam dark:text-dark-foam';
  return { color, style: token.item.color ? `color: ${token.item.color}` : undefined };
}

function makePlain(view: EditorView, token: QuickAddToken) {
  view.dispatch(view.state.tr.addMark(token.from + textStart, token.to + textStart, plainPin(view.state, token)));
}

function makeClickedTokenPlain(view: EditorView, position: number, event: MouseEvent): boolean {
  const onHighlight = event.target instanceof Element && !!event.target.closest('.quick-add-token');
  const offset = position - textStart;
  const token = activeTokens(view.state).find(({ from, to }) => from <= offset && offset <= to);

  if (!view.editable || !onHighlight || !token) {
    return false;
  }

  makePlain(view, token);
  return true;
}

function handleKey(view: EditorView, event: KeyboardEvent): boolean {
  if (event.isComposing) {
    return false;
  }
  if (event.key === 'Enter') {
    // Like a text input: no line break, the form submits.
    view.dom.closest('form')?.requestSubmit();
    return true;
  }

  return event.key === 'Backspace' && makeTokenBeforeCursorPlain(view, event);
}

function makeTokenBeforeCursorPlain(view: EditorView, event: KeyboardEvent): boolean {
  const { selection } = view.state;
  const hasModifier = event.ctrlKey || event.metaKey || event.altKey;
  const token = activeTokens(view.state).find(({ to }) => to + textStart === selection.from);

  if (hasModifier || !selection.empty || !token) {
    return false;
  }

  makePlain(view, token);
  return true;
}

function oneLine(slice: Slice, schema: Schema): Slice {
  const text = slice.content.textBetween(0, slice.content.size, ' ').replace(/\s+/g, ' ');

  return text ? new Slice(Fragment.from(schema.text(text)), 0, 0) : Slice.empty;
}
