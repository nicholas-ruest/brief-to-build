/** The reviewable document: goals, boundaries, decisions and deliverables. */
import type { Deliverable, Issue, Item, List, View } from './contract';
import { h } from './dom';
import { button, chapter, field } from './ui';

const LISTS: Record<List, string> = { goals: 'Goal', scope_in: 'In scope', scope_out: 'Out of scope', notes: 'Note' };

function itemRow(item: Item, list: List): HTMLElement {
  const moves: [List, string][] =
    list === 'scope_in' ? [['scope_out', 'Cut from scope']]
    : list === 'scope_out' ? [['scope_in', 'Bring into scope']]
    : list === 'notes' ? [['goals', 'Make goal'], ['scope_in', 'Include'], ['scope_out', 'Exclude']]
    : [];
  return h(
    'li',
    { 'data-key': item.id, class: 'row' },
    h('span', { class: 'ref' }, item.id),
    field(`${LISTS[list]} ${item.id}`, `item-${item.id}`, item.text, { 'data-change': 'item', 'data-id': item.id }, true),
    h(
      'span',
      { class: 'row-actions' },
      ...moves.map(([to, text]) => button(text, 'move', { 'data-id': item.id, 'data-to': to, 'aria-label': `${text}: ${item.id}` })),
      list === 'scope_in' && button('Add deliverable', 'cover', { 'data-id': item.id, 'aria-label': `Add deliverable for ${item.id}` }),
      button('Remove', 'remove-item', { 'data-id': item.id, 'aria-label': `Remove ${item.id}`, class: 'quiet' }),
    ),
  );
}

function adder(key: string, label: string, act: string, props: Record<string, string> = {}): HTMLElement {
  return h(
    'div',
    { class: 'adder', 'data-key': `add-${key}` },
    h('label', { class: 'sr', for: `new-${key}` }, label),
    h('input', { id: `new-${key}`, type: 'text', maxlength: 2000, placeholder: label, 'data-enter': act }),
    button('Add', act, { 'data-from': `new-${key}`, 'aria-label': label, ...props }),
  );
}

function items(list: List, values: Item[], label: string): HTMLElement {
  return h(
    'div',
    { 'data-key': `list-${list}` },
    h('ul', { class: 'entries' }, ...values.map((i) => itemRow(i, list))),
    adder(list, label, 'add-item', { 'data-list': list }),
  );
}

export function goals(view: View): HTMLElement {
  return chapter('goals', '01', 'Goals', 'The outcomes that make this worth building.', items('goals', view.plan!.goals, 'Add a goal'));
}

export function scope(view: View): HTMLElement {
  const plan = view.plan!;
  return chapter(
    'scope',
    '02',
    'Boundaries',
    'What an implementer may build, and what they must leave alone.',
    field('Reason for the next cut or removal (recorded in the handoff)', 'reason', '', { maxlength: 2000 }),
    h(
      'div',
      { class: 'boundaries' },
      h('div', {}, h('h3', {}, 'In scope'), items('scope_in', plan.scope_in, 'Add in-scope work')),
      h('div', { class: 'out' }, h('h3', {}, 'Out of scope'), items('scope_out', plan.scope_out, 'Add an exclusion')),
    ),
  );
}

export function decisions(view: View): HTMLElement {
  return chapter(
    'decisions',
    '03',
    'Open decisions',
    'Questions stay visible until someone with authority answers them.',
    h(
      'ul',
      { class: 'entries' },
      ...view.plan!.decisions.map((d) =>
        h(
          'li',
          { 'data-key': d.id, class: `decision${d.answer.trim() ? ' answered' : ''}`, id: `entry-${d.id}` },
          h('span', { class: 'ref' }, d.id),
          field(`Question ${d.id}`, `q-${d.id}`, d.question, { 'data-change': 'decision', 'data-id': d.id }, true),
          field(`Decision for ${d.id}`, `a-${d.id}`, d.answer, { 'data-change': 'decision', 'data-id': d.id, placeholder: 'Record the decision' }),
          h(
            'div',
            { class: 'row-actions' },
            h('label', { class: 'check' }, h('input', { type: 'checkbox', id: `b-${d.id}`, 'data-change': 'decision', 'data-id': d.id, checked: d.blocking }), 'Blocks the build'),
            button('Remove', 'remove-decision', { 'data-id': d.id, 'aria-label': `Remove ${d.id}`, class: 'quiet' }),
          ),
        ),
      ),
    ),
    adder('decision', 'Add an open question', 'add-decision'),
  );
}

function choices(task: Deliverable, legend: string, act: 'dep' | 'covers', options: { id: string; text: string }[], chosen: string[]): HTMLElement {
  const stale = chosen.filter((id) => !options.some((o) => o.id === id));
  return h(
    'details',
    { 'data-key': `${act}-${task.id}` },
    h('summary', {}, `${legend}: ${chosen.length ? chosen.join(', ') : 'none'}`),
    h(
      'fieldset',
      {},
      h('legend', { class: 'sr' }, `${legend} for ${task.id}`),
      ...options.map((o) =>
        h(
          'label',
          { class: 'check', 'data-key': o.id },
          h('input', { type: 'checkbox', id: `${act}-${task.id}-${o.id}`, 'data-act': act, 'data-id': task.id, 'data-other': o.id, checked: chosen.includes(o.id) }),
          `${o.id} ${o.text || 'Untitled'}`,
        ),
      ),
      ...stale.map((id) => button(`Unlink missing ${id}`, act, { 'data-id': task.id, 'data-other': id, 'data-key': `x-${id}` })),
    ),
  );
}

function card(view: View, task: Deliverable, issues: Issue[]): HTMLElement {
  const plan = view.plan!;
  return h(
    'article',
    { class: 'card', 'data-key': task.id, id: `entry-${task.id}`, 'aria-label': `Deliverable ${task.id}`, tabindex: -1 },
    h(
      'div',
      { class: 'card-head' },
      h('span', { class: 'ref' }, task.id),
      field(`Title of ${task.id}`, `title-${task.id}`, task.title, { 'data-change': 'task', 'data-id': task.id, class: 'title' }, true),
      h(
        'label',
        { class: 'priority' },
        h('span', { class: 'label' }, 'Priority'),
        h(
          'select',
          { id: `priority-${task.id}`, 'data-change': 'task', 'data-id': task.id, value: task.priority },
          h('option', { value: 'must', selected: task.priority === 'must' }, 'Must'),
          h('option', { value: 'should', selected: task.priority === 'should' }, 'Should'),
          h('option', { value: 'could', selected: task.priority === 'could' }, 'Could'),
        ),
      ),
    ),
    choices(task, 'Delivers', 'covers', plan.scope_in, task.covers),
    choices(task, 'Waits for', 'dep', plan.deliverables.filter((d) => d.id !== task.id).map((d) => ({ id: d.id, text: d.title })), task.depends_on),
    h(
      'label',
      { class: 'field role' },
      h('span', { class: 'label' }, 'Agent role or owner (optional)'),
      h('input', { id: `role-${task.id}`, type: 'text', maxlength: 2000, value: task.agent_role, 'aria-label': `Agent role or owner of ${task.id}`, 'data-change': 'role', 'data-id': task.id }),
    ),
    h(
      'ol',
      { class: 'criteria' },
      ...task.criteria.map((c, n) =>
        h(
          'li',
          { 'data-key': `${task.id}-c${n}` },
          field('Must be true', `cs-${task.id}-${n}`, c.statement, { 'data-change': 'criterion', 'data-id': task.id, 'data-index': n }),
          field('Proven by (measurable evidence)', `ce-${task.id}-${n}`, c.evidence, { 'data-change': 'criterion', 'data-id': task.id, 'data-index': n }),
          button('Remove', 'remove-criterion', { 'data-id': task.id, 'data-index': n, class: 'quiet', 'aria-label': `Remove criterion ${n + 1} of ${task.id}` }),
        ),
      ),
    ),
    h(
      'div',
      { class: 'row-actions' },
      button('Add criterion', 'add-criterion', { 'data-id': task.id, 'aria-label': `Add criterion to ${task.id}` }),
      button('Delete deliverable', 'remove-task', { 'data-id': task.id, class: 'quiet', 'aria-label': `Delete ${task.id}` }),
    ),
    h('ul', { class: 'card-issues' }, ...issues.map((i, n) => h('li', { 'data-key': `i${n}`, class: i.blocking ? 'block' : 'warn' }, i.message))),
  );
}

export function deliverables(view: View): HTMLElement {
  return chapter(
    'deliverables',
    '04',
    'Deliverables',
    'Each one names what it delivers, what it waits for, and how you will know it is done.',
    ...view.plan!.deliverables.map((t) => card(view, t, view.issues.filter((i) => i.target === t.id && i.area === 'deliverables'))),
    adder('task', 'Add a deliverable', 'add-task'),
  );
}

export function appendix(view: View): HTMLElement {
  const plan = view.plan!;
  return chapter(
    'appendix',
    '06',
    'Source and history',
    'Lines the triage did not place are kept here so nothing disappears.',
    h('h3', {}, `Unplaced notes (${plan.notes.length})`),
    items('notes', plan.notes, 'Add a note'),
    h('details', { 'data-key': 'brief' }, h('summary', {}, 'Original brief'), h('pre', {}, plan.brief || 'This plan was started blank.')),
    h(
      'details',
      { 'data-key': 'history' },
      h('summary', {}, `Scope changes (${plan.changes.length})`),
      h('ul', {}, ...plan.changes.map((c, n) => h('li', { 'data-key': `h${n}` }, `${c.action}: ${c.item} “${c.text}”${c.reason ? ` — ${c.reason}` : ''}`))),
    ),
  );
}
