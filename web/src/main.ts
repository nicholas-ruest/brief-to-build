/** Thin controller: turns DOM events into Rust commands and renders the reply. */
import './style.css';
import { agentBoundaries, typedBoundaries } from './boundaries';
import type { Command, List, View } from './contract';
import { h, patch } from './dom';
import { graph } from './graph';
import { examplePreview } from './preview';
import { appendix, decisions, deliverables, goals, scope } from './sections';
import { button, chapter } from './ui';
import init, { App } from './wasm/btb_wasm';

const KEY = 'brief-to-build/draft';
const root = document.getElementById('app')!;

let app: App;
let view: View;
let composing = false;
let selected = '';
let message = '';
let saved = '';
let packet = '';

const value = (id: string) => (document.getElementById(id) as HTMLInputElement | HTMLTextAreaElement | null)?.value ?? '';

function persist(): void {
  try {
    if (view.plan) {
      localStorage.setItem(KEY, app.save());
      saved = 'Saved in this browser';
    } else {
      localStorage.removeItem(KEY);
      saved = '';
    }
  } catch {
    saved = 'Not saved: browser storage is unavailable or full. Export the JSON to keep your work.';
  }
}

function send(command: Command): boolean {
  try {
    view = JSON.parse(app.dispatch(JSON.stringify(command))) as View;
    message = '';
    packet = '';
    persist();
    render();
    return true;
  } catch (error) {
    message = error instanceof Error ? error.message : String(error);
    render();
    return false;
  }
}

function intake(): HTMLElement {
  return h(
    'main',
    { id: 'main', class: 'intake', 'data-key': 'intake', tabindex: -1 },
    h(
      'div',
      { class: 'entry' },
      h('h1', {}, 'Brief to Build'),
      h('p', { class: 'standfirst' }, 'Edit the plan your coding agent reads before it changes the repository.'),
      h('label', { class: 'field' }, h('span', { class: 'label' }, 'Project name'), h('input', { id: 'intake-title', type: 'text', maxlength: 2000, value: value('intake-title') })),
      h('label', { class: 'field' }, h('span', { class: 'label' }, 'Your brief'), h('textarea', { id: 'intake-brief', rows: 9, class: 'sheet', value: value('intake-brief'), placeholder: 'Paste the email, notes or ticket. Headings such as “Goals:” and “Out of scope:” help, but are not required.' })),
      h(
        'div',
        { class: 'actions' },
        button('Draft the scope', 'draft', { class: 'primary' }),
        button('Use the example brief', 'example'),
        button('Start blank', 'blank'),
        button('Open saved JSON', 'open'),
        view.plan ? button('Back to current plan', 'cancel') : null,
      ),
      h('p', { class: 'hint' }, 'Sorted by plain wording rules, not AI. Nothing is invented, and your text stays in this browser.'),
    ),
    examplePreview(),
  );
}

function rail(): HTMLElement {
  const blocking = view.issues.filter((i) => i.blocking).length;
  const links = [['goals', 'Goals'], ['scope', 'Boundaries'], ['agent', 'Agent limits'], ['decisions', 'Decisions'], ['deliverables', 'Deliverables'], ['map', 'Dependencies'], ['appendix', 'Source'], ['handoff', 'Handoff']] as const;
  return h(
    'aside',
    { class: 'rail', 'data-key': 'rail' },
    h('nav', { 'aria-label': 'Sections' }, ...links.map(([id, text]) => h('a', { href: `#${id}` }, text))),
    h(
      'div',
      { class: `readiness ${view.ready ? 'ready' : ''}` },
      h('div', { role: 'status' }, h('h2', {}, view.ready ? 'Ready to hand off' : `${blocking} to resolve`)),
      h(
        'ul',
        {},
        ...view.issues.map((i, n) =>
          h('li', { 'data-key': `r${n}`, class: i.blocking ? 'block' : 'warn' }, button(i.message, 'goto', { 'data-target': i.target, 'data-area': i.area })),
        ),
      ),
    ),
  );
}

function workspace(): HTMLElement {
  const plan = view.plan!;
  return h(
    'div',
    { 'data-key': 'workspace' },
    h(
      'header',
      { class: 'masthead' },
      h('p', { class: 'brand' }, 'Brief to Build'),
      h('label', { class: 'name' }, h('span', { class: 'sr' }, 'Project name'), h('input', { id: 'title', type: 'text', maxlength: 2000, value: plan.title, 'data-change': 'title' })),
      h(
        'div',
        { class: 'actions' },
        button('Undo', 'undo', { disabled: !view.can_undo }),
        button('New brief', 'new'),
        button('Open JSON', 'open'),
        button('Export JSON', 'export-json'),
      ),
      h('p', { class: 'saved', role: 'status' }, saved),
    ),
    h(
      'div',
      { class: 'spread' },
      rail(),
      h(
        'main',
        { id: 'main', tabindex: -1 },
        goals(view),
        scope(view),
        agentBoundaries(view),
        decisions(view),
        deliverables(view),
        chapter('map', '05', 'Dependency order', 'Read left to right. Anything in the first column can start now.', graph(view, selected)),
        appendix(view),
        chapter(
          'handoff',
          '07',
          'Agent handoff',
          view.ready ? 'Save the JSON as .btb/plan.json in your repository for the agent CLI. Use Markdown for a readable copy.' : 'Locked until every blocking item is resolved. JSON export of the draft is always available.',
          h(
            'div',
            { class: 'actions' },
            button('Preview packet', 'preview', { disabled: !view.ready }),
            button('Download handoff (.md)', 'export-md', { class: 'primary', disabled: !view.ready }),
          ),
          packet ? h('pre', { class: 'packet', tabindex: 0, 'data-key': 'packet' }, packet) : null,
        ),
      ),
    ),
  );
}

function render(): void {
  const next = h(
    'div',
    { id: 'app' },
    h('p', { class: `alert ${message ? '' : 'sr'}`, role: 'alert', 'data-key': 'alert' }, message),
    !view.plan || composing ? intake() : workspace(),
    h('footer', { 'data-key': 'foot' }, 'MIT licensed. No account, no server, no tracking. Nothing you type is executed.'),
    h('input', { type: 'file', id: 'file', accept: '.json,application/json', hidden: true, 'data-key': 'file', 'data-change': 'file' }),
  );
  patch(root, next);
}

function download(name: string, text: string, type: string): void {
  const url = URL.createObjectURL(new Blob([text], { type }));
  const link = h('a', { href: url, download: name });
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

const slug = () => view.plan!.title.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '').slice(0, 60) || 'plan';
const replaceOk = () => !view.plan || window.confirm('Replace the current plan? Export its JSON first if you want to keep it. Undo works until you reload.');

function toggle(list: string[], id: string): string[] {
  return list.includes(id) ? list.filter((x) => x !== id) : [...list, id];
}

function editTask(id: string, change: { depends_on?: string[]; covers?: string[] } = {}): void {
  const task = view.plan!.deliverables.find((d) => d.id === id)!;
  send({
    type: 'edit_deliverable',
    id,
    title: change.depends_on || change.covers ? task.title : value(`title-${id}`),
    priority: (value(`priority-${id}`) || task.priority) as typeof task.priority,
    depends_on: change.depends_on ?? task.depends_on,
    covers: change.covers ?? task.covers,
  });
}

function goto(target: string, area: string): void {
  const el = document.getElementById(`entry-${target}`) ?? document.getElementById(`item-${target}`) ?? document.getElementById(area);
  el?.scrollIntoView({ block: 'center' });
  el?.focus({ preventScroll: true });
}

function act(el: Element): void {
  const d = (name: string) => el.getAttribute(`data-${name}`) ?? '';
  const id = d('id');
  const typed = () => {
    const input = document.getElementById(d('from')) as HTMLInputElement;
    return input.value.trim();
  };
  const add = (command: (text: string) => Command) => {
    const text = typed();
    const input = document.getElementById(d('from')) as HTMLInputElement;
    if (!text) input.focus();
    else if (send(command(text))) input.value = '';
  };
  const reason = () => value('reason');
  const clearReason = () => {
    const input = document.getElementById('reason') as HTMLTextAreaElement | null;
    if (input) input.value = '';
  };
  switch (d('act')) {
    case 'draft':
      if (replaceOk() && send({ type: 'from_brief', title: value('intake-title'), brief: value('intake-brief') })) {
        composing = false;
        selected = '';
        render();
        window.scrollTo({ top: 0, behavior: 'instant' });
        document.getElementById('main')!.focus({ preventScroll: true });
      }
      break;
    case 'example':
      (document.getElementById('intake-title') as HTMLInputElement).value = view.example_title;
      (document.getElementById('intake-brief') as HTMLTextAreaElement).value = view.example_brief;
      document.getElementById('intake-brief')!.focus();
      break;
    case 'blank':
      if (replaceOk() && send({ type: 'blank' })) {
        composing = false;
        render();
      }
      break;
    case 'new':
      composing = true;
      render();
      break;
    case 'cancel':
      composing = false;
      render();
      break;
    case 'open':
      document.getElementById('file')!.click();
      break;
    case 'undo':
      send({ type: 'undo' });
      break;
    case 'export-json':
      download(`${slug()}.brief.json`, app.save(), 'application/json');
      break;
    case 'preview':
      packet = app.markdown();
      render();
      break;
    case 'export-md':
      download(`${slug()}.handoff.md`, app.markdown(), 'text/markdown');
      break;
    case 'add-item':
      add((text) => ({ type: 'add_item', list: d('list') as List, text }));
      break;
    case 'move':
      if (send({ type: 'move_item', id, to: d('to') as List, reason: reason() })) clearReason();
      break;
    case 'remove-item':
      if (send({ type: 'remove_item', id, reason: reason() })) clearReason();
      break;
    case 'cover': {
      const item = view.plan!.scope_in.find((i) => i.id === id)!;
      send({ type: 'add_deliverable', title: item.text, covers: [id] });
      break;
    }
    case 'add-decision':
      add((question) => ({ type: 'add_decision', question }));
      break;
    case 'remove-decision':
      send({ type: 'remove_decision', id });
      break;
    case 'add-task':
      add((title) => ({ type: 'add_deliverable', title, covers: [] }));
      break;
    case 'remove-task':
      send({ type: 'remove_deliverable', id });
      break;
    case 'add-criterion':
      send({ type: 'add_criterion', id });
      break;
    case 'remove-criterion':
      send({ type: 'remove_criterion', id, index: Number(d('index')) });
      break;
    case 'dep':
    case 'covers': {
      const task = view.plan!.deliverables.find((t) => t.id === id)!;
      const key = d('act') === 'dep' ? 'depends_on' : 'covers';
      editTask(id, { [key]: toggle(task[key], d('other')) });
      break;
    }
    case 'select':
      selected = selected === id ? '' : id;
      render();
      break;
    case 'goto':
      goto(d('target'), d('area'));
      break;
  }
}

async function openFile(input: HTMLInputElement): Promise<void> {
  const file = input.files?.[0];
  input.value = '';
  if (!file) return;
  if (file.size > 1_500_000) {
    message = 'That file is too large to be a Brief to Build plan.';
    render();
  } else {
    const json = await file.text();
    if (replaceOk() && send({ type: 'import', json })) {
      composing = false;
      selected = '';
      render();
    }
  }
}

function change(el: Element): void {
  const id = el.getAttribute('data-id') ?? '';
  switch (el.getAttribute('data-change')) {
    case 'title':
      send({ type: 'set_title', title: value('title') });
      break;
    case 'item':
      send({ type: 'edit_item', id, text: value(`item-${id}`) });
      break;
    case 'decision':
      send({
        type: 'edit_decision',
        id,
        question: value(`q-${id}`),
        answer: value(`a-${id}`),
        blocking: (document.getElementById(`b-${id}`) as HTMLInputElement).checked,
      });
      break;
    case 'task':
      editTask(id);
      break;
    case 'role':
      send({ type: 'set_agent_role', id, role: value(`role-${id}`) });
      break;
    case 'boundaries': {
      const input = el as HTMLTextAreaElement;
      const typed = input.value;
      // A refused edit stays on screen so it can be shortened, not retyped.
      if (!send({ type: 'set_boundaries', boundaries: typedBoundaries(value) })) input.value = typed;
      break;
    }
    case 'criterion': {
      const index = Number(el.getAttribute('data-index'));
      send({ type: 'edit_criterion', id, index, statement: value(`cs-${id}-${index}`), evidence: value(`ce-${id}-${index}`) });
      break;
    }
    case 'file':
      void openFile(el as HTMLInputElement);
      break;
  }
}

root.addEventListener('click', (event) => {
  const el = (event.target as Element).closest('[data-act]');
  // Checkboxes report through `change`.
  if (el && !(el instanceof HTMLInputElement)) act(el);
});
root.addEventListener('change', (event) => {
  const el = event.target as Element;
  if (el instanceof HTMLInputElement && el.type === 'checkbox' && el.dataset['act']) act(el);
  else if (el.hasAttribute('data-change')) change(el);
});
root.addEventListener('keydown', (event) => {
  const el = event.target as Element;
  if (event.key === 'Enter' && el.hasAttribute('data-enter')) {
    event.preventDefault();
    (el.nextElementSibling as HTMLButtonElement).click();
  } else if ((event.key === 'Enter' || event.key === ' ') && el.matches('g[data-act]')) {
    event.preventDefault();
    act(el);
  }
});

async function start(): Promise<void> {
  await init();
  app = new App();
  view = JSON.parse(app.view()) as View;
  let draft: string | null = null;
  try {
    draft = localStorage.getItem(KEY);
    if (draft) {
      view = JSON.parse(app.restore(draft)) as View;
      saved = 'Draft reopened from this browser';
    }
  } catch (error) {
    if (draft) localStorage.setItem(`${KEY}.rejected`, draft);
    message = `The saved draft could not be reopened and was set aside. ${error instanceof Error ? error.message : ''}`;
  }
  root.replaceChildren();
  render();
}

start().catch((error: unknown) => {
  root.replaceChildren(h('p', { class: 'alert', role: 'alert' }, `The planning engine could not load. Your saved draft is untouched. ${String(error)}`));
});
