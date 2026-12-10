import type { Extensions } from "@tiptap/vue-3";
import type { Node } from "@tiptap/pm/model";
import { TaskItem, TaskList } from "@tiptap/extension-list";
import { Placeholder } from "@tiptap/extensions";
import { Markdown } from "@tiptap/markdown";
import StarterKit from "@tiptap/starter-kit";

interface TaskDescriptionOptions {
  placeholder?: string;
  onReadOnlyChecked?: (node: Node, checked: boolean) => boolean;
}

const linkProtocols = ["http:", "https:", "mailto:"];
const schemePattern = /^[a-z][a-z\d+.-]*:/i;
const fencePattern = /^\s*(```|~~~)/;
const checklistItemPattern = /^\s*[-*+] \[([ xX])\](?:\s|$)/;

export function isAllowedLink(url: string | undefined) {
  const parsed = url && URL.canParse(url) ? new URL(url) : null;
  return !!parsed && linkProtocols.includes(parsed.protocol);
}

/** Adds `https://` to a link typed without a scheme, e.g. `example.com`. */
export function normalizeLink(url: string) {
  const trimmed = url.trim();
  return schemePattern.test(trimmed) ? trimmed : `https://${trimmed}`;
}

export function taskDescriptionExtensions(options: TaskDescriptionOptions = {}): Extensions {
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
        defaultProtocol: "https",
        isAllowedUri: (url) => !!url && isAllowedLink(normalizeLink(url)),
      },
    }),
    TaskList,
    TaskItem.configure({ nested: false, onReadOnlyChecked: options.onReadOnlyChecked }),
    Markdown.configure({ markedOptions: { gfm: true, breaks: true } }),
  ];

  return options.placeholder
    ? [...extensions, Placeholder.configure({ placeholder: options.placeholder })]
    : extensions;
}

/** Checked state of every checklist item in the description, skipping fenced code blocks. */
function checklistStates(markdown: string) {
  let inFence = false;

  return markdown.split("\n").flatMap((line) => {
    if (fencePattern.test(line)) {
      inFence = !inFence;
      return [];
    }
    const match = inFence ? null : line.match(checklistItemPattern);
    return match ? [match[1] !== " "] : [];
  });
}

export function checklistProgress(markdown: string | null) {
  const states = checklistStates(markdown ?? "");
  const done = states.filter(Boolean).length;
  return states.length ? { done, total: states.length } : null;
}
