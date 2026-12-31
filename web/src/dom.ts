/** Minimal DOM builder and in-place patcher. Owner text only ever becomes text nodes. */

export type Child = Node | string | false | null | undefined;
export type Props = Record<string, string | number | boolean | undefined>;

const SVG = 'http://www.w3.org/2000/svg';

function fill(el: Element, props: Props, children: Child[]): void {
  for (const [name, value] of Object.entries(props)) {
    if (value === undefined || value === false) continue;
    el.setAttribute(name, value === true ? '' : String(value));
  }
  for (const child of children) {
    if (child === false || child === null || child === undefined) continue;
    el.append(child);
  }
}

export function h<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  props: Props = {},
  ...children: Child[]
): HTMLElementTagNameMap[K] {
  const el = document.createElement(tag);
  fill(el, props, children);
  // Set control state as properties so it survives patching.
  if (el instanceof HTMLTextAreaElement) el.value = String(props['value'] ?? '');
  if (el instanceof HTMLInputElement) {
    el.value = String(props['value'] ?? '');
    el.checked = props['checked'] === true;
  }
  if (el instanceof HTMLSelectElement) el.value = String(props['value'] ?? '');
  return el;
}

export function s(tag: string, props: Props = {}, ...children: Child[]): SVGElement {
  const el = document.createElementNS(SVG, tag);
  fill(el, props, children);
  return el;
}

const keyOf = (node: Node): string | null =>
  node instanceof Element ? node.getAttribute('data-key') : null;

const compatible = (a: Node, b: Node): boolean =>
  a.nodeType === b.nodeType && a.nodeName === b.nodeName && keyOf(a) === keyOf(b);

/** Make `from` look like `to` while keeping matching nodes (and therefore focus). */
export function patch(from: Node, to: Node): void {
  if (from instanceof Element && to instanceof Element) {
    // `open` belongs to the reader once a <details> exists.
    const keep = (name: string) => from.tagName === 'DETAILS' && name === 'open';
    for (const { name } of [...from.attributes]) {
      if (!to.hasAttribute(name) && !keep(name)) from.removeAttribute(name);
    }
    for (const { name, value } of [...to.attributes]) {
      if (!keep(name) && from.getAttribute(name) !== value) from.setAttribute(name, value);
    }
  } else if (from.nodeValue !== to.nodeValue) {
    from.nodeValue = to.nodeValue;
  }
  if (from instanceof HTMLTextAreaElement && to instanceof HTMLTextAreaElement) {
    if (from.value !== to.value) from.value = to.value;
    return;
  }
  const keyed = new Map<string, Node>();
  for (const node of from.childNodes) {
    const key = keyOf(node);
    if (key) keyed.set(key, node);
  }
  const wanted = [...to.childNodes];
  // Drop departed entries first: moving a focused node would blur it.
  const keys = new Set(wanted.map(keyOf));
  for (const [key, node] of keyed) {
    if (!keys.has(key)) from.removeChild(node);
  }
  wanted.forEach((next, index) => {
    const key = keyOf(next);
    let current: Node | undefined = key ? keyed.get(key) : from.childNodes[index];
    if (current && compatible(current, next)) {
      if (from.childNodes[index] !== current) from.insertBefore(current, from.childNodes[index] ?? null);
      patch(current, next);
    } else {
      current = next;
      from.insertBefore(current, from.childNodes[index] ?? null);
    }
  });
  while (from.childNodes.length > wanted.length) from.lastChild?.remove();
  if (from instanceof HTMLInputElement && to instanceof HTMLInputElement) {
    if (from.value !== to.value) from.value = to.value;
    from.checked = to.checked;
  }
  if (from instanceof HTMLSelectElement && to instanceof HTMLSelectElement) from.value = to.value;
}
