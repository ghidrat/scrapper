import * as badges from 'badges.js';
import { $, $$, esc } from 'base.js';
import { est } from 'estado.js';

export const xis =
  '<svg class="cx" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" aria-hidden="true"><path d="M2 2l8 8M10 2l-8 8"/></svg>';

export const copia =
  '<svg viewBox="0 0 16 16" width="11" height="11" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round"><rect x="5.4" y="5.4" width="7.2" height="7.2" rx="1.4"/><path d="M10.6 3.6V3.4A1.4 1.4 0 009.2 2H4.8A1.4 1.4 0 003.4 3.4v4.4a1.4 1.4 0 001.4 1.4h.2"/></svg>';

export const porta =
  '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"><path d="M6 2.5H4A1.5 1.5 0 002.5 4v8A1.5 1.5 0 004 13.5h2"/><path d="M10 5l3 3-3 3M13 8H6.5"/></svg>';

export const coroa = (dica) =>
  `<svg class="coroa" viewBox="0 0 16 16" fill="currentColor" role="img" aria-label="${dica}" data-dica="${dica}"><path d="M2 11.6l-1-6.2 3.9 2.6L8 3l3.1 5 3.9-2.6-1 6.2H2zm0 1.4h12v1.4H2z"/></svg>`;

export const selo = (texto) => `<span class="selo">${esc(texto)}</span>`;

const glitch = '<span class="selo" data-dica="Tem a insígnia de boost e não tem a de Nitro">Glitch</span>';

export function selos(m) {
  const lista = [
    m.is_owner && coroa('Dono do servidor'),
    m.guild_tag && selo(m.guild_tag),
    badges.glitch(m) && glitch,
    m.bot && selo('Bot'),
  ];
  return lista.filter(Boolean).join('');
}

export function acende(botao, on) {
  const atributo = botao.getAttribute('role') === 'radio' ? 'aria-checked' : 'aria-pressed';
  botao.classList.toggle('on', on);
  botao.setAttribute(atributo, on);
}

export function marca(grupo, chave, valor) {
  for (const botao of $$(`${grupo} button`)) acende(botao, botao.dataset[chave] === valor);
}

export function move(el, item) {
  if (!item?.offsetWidth) {
    el.classList.remove('ve');
    return;
  }
  const nasce = !el.classList.contains('ve');
  if (nasce) el.style.transition = 'none';
  el.style.setProperty('--x', `${item.offsetLeft}px`);
  el.style.setProperty('--y', `${item.offsetTop}px`);
  el.style.setProperty('--w', item.offsetWidth);
  if (nasce) {
    el.getBoundingClientRect();
    el.style.transition = '';
  }
  el.classList.add('ve');
}

export function barra() {
  const { scan, lendo, membros } = est;
  const el = $('#barra');
  el.classList.toggle('on', scan.ativo || (lendo && membros.length > 0));
  el.classList.toggle('medida', scan.ativo);
  el.style.setProperty('--p', scan.total ? Math.min(1, scan.feitos / scan.total) : 0);
}
