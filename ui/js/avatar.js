import { $, esc } from 'base.js';
import { todos } from 'estado.js';

export function liga() {
  document.addEventListener('error', (e) => quebrou(e.target), true);
}

export function cor(id) {
  const hash = [...id].reduce((soma, c) => (soma * 31 + c.charCodeAt(0)) >>> 0, 0);
  return `background-color:oklch(0.32 0.035 ${hash % 360})`;
}

export function foto(url, nome) {
  const img = url ? `<img src="${esc(url)}" alt="" loading="lazy" draggable="false">` : '';
  return `${img}<span class="letra">${esc(letras(nome))}</span>`;
}

export function html({ id, avatar_url: url, display_name: nome }, tam = '') {
  const propria = url?.includes('/embed/avatars/') ? null : url;
  const classe = classes('avatar', tam, propria && 'foto');
  return `<span class="${classe}" style="${cor(id)}">${foto(propria, nome)}</span>`;
}

export function guild(el, { id, name, icon_url: url }, tam) {
  const tudo = id === todos;
  el.className = classes('gi', tam, tudo && 'fio', url && 'foto');
  el.style.cssText = tudo ? '' : cor(id);
  el.innerHTML = tudo ? $('#todos svg').outerHTML : foto(url, name);
}

function quebrou(img) {
  const dono = img.closest?.('.avatar, .gi');
  if (!dono) return;
  dono.classList.remove('foto');
  img.remove();
}

const classes = (...nomes) => nomes.filter(Boolean).join(' ');

function letras(nome) {
  const partes = nome.match(/[\p{L}\p{N}]+/gu);
  if (!partes) return [...nome.trim()][0] ?? '?';
  const primeira = ([c]) => c;
  const ultima = partes.length > 1 ? primeira(partes.at(-1)) : '';
  return (primeira(partes[0]) + ultima).toUpperCase();
}
