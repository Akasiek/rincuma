import type { Extensions } from '@tiptap/vue-3';
import { TaskItem, TaskList } from '@tiptap/extension-list';
import { Placeholder } from '@tiptap/extensions';
import { Markdown } from '@tiptap/markdown';
import StarterKit from '@tiptap/starter-kit';

const linkProtocols = ['http:', 'https:', 'mailto:'];
const schemePattern = /^[a-z][a-z\d+.-]*:/i;

export function isAllowedLink(url: string | undefined) {
  const parsed = url && URL.canParse(url) ? new URL(url) : null;
  return !!parsed && linkProtocols.includes(parsed.protocol);
}

/** Adds `https://` to a link typed without a scheme, e.g. `example.com`. */
export function normalizeLink(url: string) {
  const trimmed = url.trim();
  return schemePattern.test(trimmed) ? trimmed : `https://${trimmed}`;
}

/** The editor setup of project descriptions, which #17 reuses for task descriptions. */
export function descriptionExtensions(placeholder?: string): Extensions {
  const extensions: Extensions = [
    StarterKit.configure({
      heading: false,
      horizontalRule: false,
      underline: false,
      trailingNode: false,
      link: {
        autolink: true,
        linkOnPaste: true,
        openOnClick: false,
        defaultProtocol: 'https',
        isAllowedUri: (url) => !!url && isAllowedLink(normalizeLink(url)),
      },
    }),
    TaskList,
    TaskItem.configure({ nested: false }),
    Markdown.configure({ markedOptions: { gfm: true, breaks: true } }),
  ];

  return placeholder ? [...extensions, Placeholder.configure({ placeholder })] : extensions;
}

/** The first non-empty line of a Markdown description as plain text, for one-line previews. */
export function descriptionPreview(markdown: string | null) {
  const line = markdown?.split('\n').find((text) => text.trim()) ?? '';

  return line
    .replace(/^\s*(?:[>#]+|[-*+]|\d+\.)?\s*(?:\[[ xX]\]\s*)?/, '')
    .replace(/\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/[*_~`\\]/g, '')
    .trim();
}
