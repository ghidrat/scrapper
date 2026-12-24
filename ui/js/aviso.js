import { $, manda } from 'base.js';

const dura = 2800;
const saida = 230;

let copiado = '';

export const diz = (msg) => mostra(msg, 'aviso');

export const erro = (msg) => mostra(msg, 'aviso aerr');

export function copia(texto, msg = 'Copiado.') {
  if (!texto) return;
  copiado = msg;
  manda({ type: 'copia', texto });
}

export const copiou = () => diz(copiado);

function mostra(msg, classe) {
  const el = document.createElement('div');
  el.className = classe;
  el.textContent = msg;
  $('#avisos').append(el);
  setTimeout(() => {
    el.classList.add('some');
    setTimeout(() => el.remove(), saida);
  }, dura);
}
