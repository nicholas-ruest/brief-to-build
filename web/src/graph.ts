/** Draws the Rust-computed layout; no ordering logic lives here. */
import type { View } from './contract';
import { h, s } from './dom';

const W = 208;
const H = 62;
const GX = 56;
const GY = 18;

function related(view: View, id: string, down: boolean): Set<string> {
  const found = new Set<string>();
  const queue = [id];
  for (let current = queue.pop(); current; current = queue.pop()) {
    for (const e of view.graph.edges) {
      const [near, far] = down ? [e.from, e.to] : [e.to, e.from];
      if (near === current && !found.has(far)) {
        found.add(far);
        queue.push(far);
      }
    }
  }
  return found;
}

export function graph(view: View, selected: string): HTMLElement {
  const tasks = view.plan!.deliverables;
  if (!tasks.length) return h('p', { class: 'empty', 'data-key': 'g-empty' }, 'Add deliverables to see their order.');
  const title = (id: string) => tasks.find((t) => t.id === id)?.title || 'Untitled';
  const at = new Map(view.graph.order.map((p) => [p.id, { x: 12 + p.layer * (W + GX), y: 36 + p.row * (H + GY) }]));
  const width = 24 + (Math.max(...view.graph.order.map((p) => p.layer)) + 1) * (W + GX) - GX;
  const height = 60 + (Math.max(...view.graph.order.map((p) => p.row)) + 1) * (H + GY);
  const up = related(view, selected, false);
  const down = related(view, selected, true);
  const inCycle = new Set(view.graph.cycles.flat());
  const role = (id: string) =>
    id === selected ? 'selected' : up.has(id) ? 'upstream' : down.has(id) ? 'downstream' : selected ? 'dim' : '';

  const edges = view.graph.edges.map((e) => {
    const a = at.get(e.from)!;
    const b = at.get(e.to)!;
    const x1 = a.x + W;
    const y1 = a.y + H / 2;
    const x2 = b.x;
    const y2 = b.y + H / 2;
    const bend = Math.max(40, Math.abs(x2 - x1) / 2);
    const lit = selected && [e.from, e.to].every((n) => n === selected || up.has(n) || down.has(n));
    return s('path', {
      'data-key': `e-${e.from}-${e.to}`,
      class: `edge${e.cyclic ? ' cyclic' : ''}${lit ? ' lit' : ''}`,
      d: e.from === e.to ? `M${x1} ${y1} c48 -52 48 52 0 8` : `M${x1} ${y1} C${x1 + bend} ${y1} ${x2 - bend} ${y2} ${x2} ${y2}`,
      'marker-end': 'url(#arrow)',
    });
  });

  const nodes = view.graph.order.map((p) => {
    const { x, y } = at.get(p.id)!;
    const name = title(p.id);
    return s(
      'g',
      {
        'data-key': `n-${p.id}`,
        'data-act': 'select',
        'data-id': p.id,
        class: `node ${role(p.id)}${inCycle.has(p.id) ? ' cycle' : ''}`,
        tabindex: 0,
        role: 'button',
        'aria-pressed': String(p.id === selected),
        'aria-label': `${p.id}: ${name}. Stage ${p.layer + 1}.${inCycle.has(p.id) ? ' Part of a dependency cycle.' : ''}`,
      },
      s('rect', { x, y, width: W, height: H, rx: 3 }),
      s('text', { x: x + 12, y: y + 22, class: 'node-id' }, `${p.id}  ·  ${tasks.find((t) => t.id === p.id)!.priority}`),
      s('text', { x: x + 12, y: y + 45 }, name.length > 26 ? `${name.slice(0, 25)}…` : name),
    );
  });

  const stages = [...new Set(view.graph.order.map((p) => p.layer))].map((layer) =>
    s('text', { 'data-key': `s-${layer}`, class: 'stage', x: 12 + layer * (W + GX), y: 20 }, layer === 0 ? 'Start now' : `Stage ${layer + 1}`),
  );

  const current = tasks.find((t) => t.id === selected);
  const inspector = current
    ? h(
        'div',
        { class: 'inspector', 'data-key': `i-${current.id}` },
        h('h3', {}, `${current.id} waits for`),
        ...tasks
          .filter((t) => t.id !== current.id)
          .map((t) =>
            h(
              'label',
              { class: 'check', 'data-key': `gd-${current.id}-${t.id}` },
              h('input', { type: 'checkbox', id: `graph-dep-${t.id}`, 'data-act': 'dep', 'data-id': current.id, 'data-other': t.id, checked: current.depends_on.includes(t.id) }),
              `${t.id} ${t.title || 'Untitled'}`,
            ),
          ),
        h('p', { class: 'hint' }, `${up.size} upstream, ${down.size} downstream.`),
      )
    : h('p', { class: 'hint', 'data-key': 'i-none' }, 'Select a deliverable to trace what it waits for and what it unblocks, and to edit its predecessors.');

  return h(
    'div',
    { 'data-key': 'g' },
    h(
      'div',
      { class: 'canvas', tabindex: 0, role: 'group', 'aria-label': 'Dependency map, scrollable' },
      s(
        'svg',
        { width, height, viewBox: `0 0 ${width} ${height}` },
        s('defs', {}, s('marker', { id: 'arrow', viewBox: '0 0 8 8', refX: 7, refY: 4, markerWidth: 7, markerHeight: 7, orient: 'auto' }, s('path', { d: 'M0 0L8 4L0 8z', class: 'head' }))),
        ...stages,
        ...edges,
        ...nodes,
      ),
    ),
    inspector,
    h('h3', {}, view.graph.cycles.length ? 'Listed order (cycle must be broken first)' : 'Build order'),
    h('ol', { class: 'order' }, ...view.graph.order.map((p) => h('li', { 'data-key': `o-${p.id}` }, `${p.id} ${title(p.id)}`))),
  );
}
