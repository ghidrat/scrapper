import * as badges from 'badges.js';
import { $, $$, esc } from 'base.js';
import { est } from 'estado.js';
import { grupos } from 'nomes.js';
import * as pecas from 'pecas.js';
import { num } from 'texto.js';

export function pinta(texto = '') {
  const q = texto.trim().toLowerCase();
  const combina = ([id, nome]) => id.includes(q) || nome.toLowerCase().includes(q);
  const achados = grupos
    .map(({ titulo, badges }) => ({ titulo, lista: Object.entries(badges).filter(combina) }))
    .filter(({ lista }) => lista.length);
  $('#grade').innerHTML = achados.map(grupo).join('') || '<p class="leve">Nenhuma badge com esse nome.</p>';
  conta();
}

export function conta() {
  const totais = soma();
  for (const botao of $$('#grade .pick')) {
    const { badge } = botao.dataset;
    const total = totais.get(badge) ?? 0;
    const marcada = est.filtros.selectedBadges.has(badge);
    pecas.acende(botao, marcada);
    botao.classList.toggle('zero', !total && !marcada);
    botao.lastElementChild.textContent = total ? num(total) : '';
  }
}

function grupo({ titulo, lista }) {
  return `<div><h4>${esc(titulo)}</h4><div class="duas">${lista.map(html).join('')}</div></div>`;
}

function html([id, nome]) {
  return `<button class="pick" type="button" data-badge="${id}">
    <img src="${badges.imagem({ id })}" alt="" draggable="false"><span>${esc(nome)}</span><small></small>
  </button>`;
}

function soma() {
  const totais = new Map();
  for (const m of est.membros) {
    for (const id of badges.ids(m)) totais.set(id, (totais.get(id) ?? 0) + 1);
  }
  return totais;
}
