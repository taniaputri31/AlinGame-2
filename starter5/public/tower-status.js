import { floors } from './tower.js';

// Ringkasan progres tiga tingkat menara dari flags akun.
export function towerSummary(flags = {}) {
  const levels = floors.map((floor, index) => ({
    id: index + 1,
    name: floor.name,
    done: Boolean(floor.done(flags)),
  }));
  const count = levels.filter((level) => level.done).length;
  return { count, total: levels.length, complete: count === levels.length, levels };
}

// Panel "Progres 3 Tingkat Menara": judul, chip per tingkat, dan tingkat berikutnya.
export function renderTowerProgress(container, flags) {
  const { count, total, complete, levels } = towerSummary(flags);
  const title = document.createElement('p');
  title.className = 'tower-progress-title';
  title.textContent = `Progres menara · ${count}/${total} tingkat`;
  const list = document.createElement('ul');
  list.className = 'tower-chips';
  for (const level of levels) {
    const item = document.createElement('li');
    item.className = level.done ? 'done' : 'todo';
    item.textContent = `${level.id === total ? 'Puncak' : `Lantai ${level.id}`} ${level.done ? '✓' : '○'}`;
    item.title = level.name;
    list.append(item);
  }
  const next = levels.find((level) => !level.done);
  const note = document.createElement('p');
  note.className = `tower-progress-note ${complete ? 'complete' : 'pending'}`;
  note.textContent = complete
    ? 'Guardian Eigen dikalahkan. Ketiga tingkat menara terverifikasi.'
    : `Berikutnya: ${next.name}.`;
  container.replaceChildren(title, list, note);
}

// Pratinjau arah laser (A v) sebagai teks dan panah. Dipanggil hanya setelah lantai 2 terverifikasi.
export function renderBeamPreview(container, beam) {
  const [x, y] = beam;
  const length = Math.hypot(x, y);
  const angle = (Math.atan2(y, x) * 180) / Math.PI;
  const fmt = (n) => String(Number(n.toFixed(3)));
  const heading = document.createElement('p');
  heading.className = 'beam-heading';
  heading.textContent = `Arah laser terverifikasi: A v = (${fmt(x)}, ${fmt(y)})`;
  const detail = document.createElement('p');
  detail.className = 'beam-detail';
  detail.textContent = length > 0
    ? `Panjang ${fmt(length)} · sudut ${fmt(angle)}° dari sumbu x positif.`
    : 'Vektor nol: laser tidak bergerak.';

  const ns = 'http://www.w3.org/2000/svg';
  const size = 120, mid = size / 2, margin = 14;
  const scale = length > 0 ? (mid - margin) / length : 1;
  const svg = document.createElementNS(ns, 'svg');
  svg.setAttribute('viewBox', `0 0 ${size} ${size}`);
  svg.setAttribute('width', String(size));
  svg.setAttribute('height', String(size));
  svg.setAttribute('role', 'img');
  svg.setAttribute('aria-label', `Panah arah laser menuju (${fmt(x)}, ${fmt(y)})`);
  const line = (x1, y1, x2, y2, cls) => {
    const node = document.createElementNS(ns, 'line');
    for (const [name, value] of Object.entries({ x1, y1, x2, y2, class: cls })) node.setAttribute(name, String(value));
    svg.append(node);
  };
  line(4, mid, size - 4, mid, 'beam-axis');
  line(mid, 4, mid, size - 4, 'beam-axis');
  if (length > 0) {
    const tipX = mid + x * scale, tipY = mid - y * scale;
    const dx = x / length, dy = -y / length;
    line(mid, mid, tipX, tipY, 'beam-arrow');
    const head = document.createElementNS(ns, 'polygon');
    const back = 8, half = 4;
    const points = [
      [tipX, tipY],
      [tipX - dx * back - dy * half, tipY - dy * back + dx * half],
      [tipX - dx * back + dy * half, tipY - dy * back - dx * half],
    ];
    head.setAttribute('points', points.map(([px, py]) => `${px.toFixed(2)},${py.toFixed(2)}`).join(' '));
    head.setAttribute('class', 'beam-head');
    svg.append(head);
  }
  container.replaceChildren(heading, detail, svg);
}