import { describe, expect, it } from 'vitest';
import { h, patch } from './dom';

const view = (items: string[]) =>
  h('div', {}, ...items.map((id) => h('input', { 'data-key': id, value: id.toUpperCase() })));

describe('patch', () => {
  it('keeps keyed nodes and focus across reorder and removal', () => {
    const root = view(['a', 'b', 'c']);
    document.body.replaceChildren(root);
    const b = root.children[1] as HTMLInputElement;
    b.focus();
    patch(root, view(['b', 'c']));
    expect(root.children[0]).toBe(b);
    expect(document.activeElement).toBe(b);
    expect(root.children).toHaveLength(2);
  });

  it('never parses owner text as markup', () => {
    const el = h('p', {}, '<img src=x onerror=alert(1)>');
    expect(el.children).toHaveLength(0);
    expect(el.textContent).toContain('<img');
  });
});
