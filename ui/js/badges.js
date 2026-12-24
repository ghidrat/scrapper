import { $, esc } from 'base.js';
import { est } from 'estado.js';

const reserva =
  "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'%3E%3Ccircle cx='12' cy='12' r='10' fill='%23202026'/%3E%3Cpath d='M12 6.2l1.75 3.72 4.05.52-2.98 2.8.77 4.04L12 15.3l-3.59 1.98.77-4.04-2.98-2.8 4.05-.52z' fill='%23f4f4f6'/%3E%3C/svg%3E";

const artes = new Map(Object.entries(JSON.parse($('#arte').textContent)));
const urls = new Map();

export function arte(id) {
  if (!urls.has(id) && artes.has(id)) {
    urls.set(id, URL.createObjectURL(new Blob([artes.get(id)], { type: 'image/svg+xml' })));
  }
  return urls.get(id);
}

export function imagem({ id, icon }) {
  const propria = arte(id);
  if (propria) return propria;
  if (icon && /^[a-f0-9]+$/i.test(icon)) return `https://cdn.discordapp.com/badge-icons/${icon}.png`;
  return arte(id.replace(/_lvl\d+$/, '_lvl1')) ?? reserva;
}

export const nitro = ({ id }) => id.startsWith('premium') || id.startsWith('nitro');

const boost = ({ id }) => id.startsWith('guild_booster');

export const de = (m) => (est.mostra === 'all' ? m.all_badges : m.visible_badges);

export const glitch = ({ enriched, private_profile: privado, visible_badges: lista }) =>
  enriched && !privado && lista.some(boost) && !lista.some(nitro);

export const tem = (lista, id) => lista.some((b) => b.id === id || (id === 'premium' && nitro(b)));

export function ids(m) {
  const lista = de(m);
  const ids = new Set(lista.map(({ id }) => id));
  if (lista.some(nitro)) ids.add('premium');
  return ids;
}

export function html(lista, max) {
  const vistas = lista.slice(0, max).map(img).join('');
  const resto = lista.slice(max).map(({ name }) => name);
  return resto.length
    ? `${vistas}<span class="mais" data-dica="${esc(resto.join('\n'))}">+${resto.length}</span>`
    : vistas;
}

function img(b) {
  const classe = b.hidden ? 'badge fraca' : 'badge';
  return `<img class="${classe}" src="${imagem(b)}" alt="" draggable="false" data-badge="${esc(b.id)}" data-dica="${esc(dica(b))}">`;
}

function dica({ name, desc, hidden }) {
  const texto = desc ? `${name} — ${desc}` : name;
  return hidden ? `${texto} (Oculta no perfil)` : texto;
}
