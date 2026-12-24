import { clica, manda, ouve } from 'base.js';

const pede = (acao) => manda({ type: 'janela', acao });

const botao = ({ target }) => target.closest('button') !== null;

export function liga() {
  clica('#topo', '[data-acao]', (el) => pede(el.dataset.acao));
  ouve('#topo', 'mousedown', (e) => {
    if (e.button === 0 && e.detail < 2 && !botao(e)) pede('arrasta');
  });
  ouve('#topo', 'dblclick', (e) => {
    if (!botao(e)) pede('maxi');
  });
}

export function maxi(on) {
  document.body.classList.toggle('maxi', on);
}
