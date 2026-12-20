/** Whether the page at `url` belongs to the link at `href`: the same path or one below it, whatever the query. */
export function isCurrentPath(url: string, href: string) {
  const path = url.split(/[?#]/)[0];

  return path === href || path.startsWith(`${href}/`);
}
