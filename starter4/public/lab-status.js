import { rooms, labComplete } from './basement.js';

// Ringkasan status Lab Matriks dari flags progres (B1-B4).
export function labSummary(flags = {}) {
  const panels = rooms.map((room, index) => ({
    id: `B${index + 1}`,
    name: room.name,
    done: Boolean(flags[room.flag]),
  }));
  const remaining = panels.filter((panel) => !panel.done);
  return {
    count: panels.length - remaining.length,
    total: panels.length,
    complete: labComplete(flags),
    panels,
    remaining,
  };
}

// Menampilkan chip B1-B4 dan status portal Lantai 5 di dalam `container`.
export function renderLabStatus(container, flags) {
  const { count, total, complete, panels, remaining } = labSummary(flags);
  const list = document.createElement('ul');
  list.className = 'lab-chips';
  for (const panel of panels) {
    const item = document.createElement('li');
    item.className = panel.done ? 'done' : 'todo';
    item.textContent = `${panel.id} ${panel.done ? '✓' : '○'}`;
    item.title = panel.name;
    list.append(item);
  }
  const gate = document.createElement('p');
  gate.className = `lab-gate ${complete ? 'open' : 'locked'}`;
  gate.textContent = complete
    ? 'Portal Lantai 5: AKTIF. Naik lewat tangga di kanan B4.'
    : `Portal Lantai 5: TERKUNCI. Selesaikan ${total - count} panel lagi (${remaining.map((panel) => panel.id).join(', ')}).`;
  container.replaceChildren(list, gate);
}