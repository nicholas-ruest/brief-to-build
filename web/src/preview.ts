/** Static illustration of a finished handoff. Authored copy; it reflects no live state. */
import { h } from './dom';

const part = (title: string, ...body: HTMLElement[]) => h('section', {}, h('h3', {}, title), ...body);

export function examplePreview(): HTMLElement {
  return h(
    'aside',
    { class: 'example', 'aria-labelledby': 'example-h' },
    h(
      'div',
      { class: 'example-sheet' },
      h('p', { class: 'stamp' }, 'Example handoff'),
      h('h2', { id: 'example-h' }, 'Clinic visit reminders'),
      part('From the brief', h('blockquote', {}, '“Too many people just don’t turn up… Patients should be able to reply to cancel. Not doing billing or deposits in this round.”')),
      part(
        'Deliverable',
        h('p', { class: 'lead' }, 'D1 · Day-before text reminder with reply to cancel'),
        h('p', { class: 'link' }, 'Delivers S1: patients are reminded and can cancel'),
      ),
      part('Accepted when', h('p', {}, 'A test reply “CANCEL” marks that visit cancelled and staff see it within 1 minute.')),
      part('Out of scope', h('p', { class: 'excluded' }, 'Billing and deposits')),
      part(
        'Agent task order',
        h('ol', {}, h('li', {}, 'Import the nightly CSV'), h('li', {}, 'Send reminders'), h('li', {}, 'Record replies for staff')),
      ),
    ),
  );
}
