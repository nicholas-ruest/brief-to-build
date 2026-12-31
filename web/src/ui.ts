/** Shared form pieces. Every control names its command through data attributes. */
import { h, type Child, type Props } from './dom';

export function field(label: string, key: string, value: string, props: Props = {}, hidden = false): HTMLElement {
  return h(
    'label',
    { 'data-key': `l-${key}`, class: 'field' },
    h('span', { class: hidden ? 'sr' : 'label' }, label),
    h('textarea', { id: key, rows: 1, maxlength: 2000, value, ...props }),
  );
}

export function button(text: string, act: string, props: Props = {}): HTMLButtonElement {
  return h('button', { type: 'button', 'data-act': act, ...props }, text);
}

export function chapter(id: string, _number: string, title: string, lede: string, ...body: Child[]): HTMLElement {
  return h(
    'section',
    { id, class: 'chapter', 'data-key': id, 'aria-labelledby': `${id}-h`, tabindex: -1 },
    h('header', {}, h('h2', { id: `${id}-h` }, title), h('p', { class: 'lede' }, lede)),
    ...body,
  );
}
