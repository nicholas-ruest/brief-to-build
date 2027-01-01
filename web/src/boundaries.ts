/** Optional delegation boundaries: one rule per line, stored and checked by Rust. */
import type { AgentBoundaries, View } from './contract';
import { h } from './dom';
import { chapter } from './ui';

const LISTS: [keyof AgentBoundaries, string, string][] = [
  ['allowed_changes', 'Allowed change areas', 'path:src/validator.rs or path:tests/validation/'],
  ['forbidden_actions', 'Forbidden actions', 'One per line'],
  ['stop_and_ask', 'Stop and ask when', 'One condition per line'],
];

export function agentBoundaries(view: View): HTMLElement {
  const current = view.plan!.agent_boundaries;
  return chapter(
    'agent',
    '',
    'Agent operating boundaries',
    'Use path: entries for files or directories the CLI may accept in a staged change. End directories with /. The agent follows written action limits and stop conditions.',
    h(
      'div',
      { class: 'agent-lists' },
      ...LISTS.map(([key, label, placeholder]) =>
        h(
          'label',
          { class: 'field' },
          h('span', { class: 'label' }, label),
          h('textarea', { id: `agent-${key}`, rows: 3, value: current[key].join('\n'), placeholder, 'data-change': 'boundaries' }),
        ),
      ),
    ),
  );
}

export function typedBoundaries(value: (id: string) => string): AgentBoundaries {
  const lines = (key: keyof AgentBoundaries) => value(`agent-${key}`).split('\n').filter((line) => line.trim());
  return { allowed_changes: lines('allowed_changes'), forbidden_actions: lines('forbidden_actions'), stop_and_ask: lines('stop_and_ask') };
}
