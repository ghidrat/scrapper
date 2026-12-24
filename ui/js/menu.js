import { $, $$, ouve } from 'base.js';

const menus = [
  { botao: '#exportar', lista: '#saidas' },
  { botao: '#ritmo', lista: '#ritmos' },
];

const passos = { ArrowDown: 1, ArrowUp: -1 };

export function liga() {
  for (const menu of menus) ouve(menu.botao, 'click', (e) => alterna(menu, e.detail === 0));
  document.addEventListener('click', (e) => {
    if (!e.target.closest('.pop')) fecha();
  });
  document.addEventListener('keydown', (e) => {
    const lista = e.target.closest('.menu');
    if (!lista || !(e.key in passos)) return;
    const itens = $$('button', lista);
    const prox = itens.indexOf(e.target) + passos[e.key];
    itens.at(prox % itens.length).focus();
    e.preventDefault();
  });
}

export function fecha() {
  for (const { botao, lista } of menus) {
    $(lista).hidden = true;
    $(botao).setAttribute('aria-expanded', 'false');
  }
}

export function sai() {
  const aberto = menus.find(({ lista }) => !$(lista).hidden);
  if (!aberto) return false;
  fecha();
  $(aberto.botao).focus();
  return true;
}

function alterna({ botao, lista }, teclado) {
  const fechado = $(lista).hidden;
  fecha();
  if (!fechado) return;
  $(lista).hidden = false;
  $(botao).setAttribute('aria-expanded', 'true');
  if (teclado) $('button', $(lista)).focus();
}
