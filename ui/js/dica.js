import { $ } from 'base.js';

const espera = 160;
const margem = 8;

let timer = null;
let alvo = null;

export function liga() {
  document.addEventListener('mouseover', (e) => {
    const el = e.target.closest('[data-dica]');
    if (!el || el === alvo) return;
    clearTimeout(timer);
    alvo = el;
    timer = setTimeout(mostra, espera);
  });
  document.addEventListener('mouseout', (e) => {
    const el = e.target.closest('[data-dica]');
    if (el && el === alvo && !el.contains(e.relatedTarget)) some();
  });
  document.addEventListener('focusin', (e) => {
    const el = e.target.closest('[data-dica]');
    if (!el || !e.target.matches(':focus-visible')) return;
    alvo = el;
    mostra();
  });
  document.addEventListener('focusout', some);
  document.addEventListener('mousedown', some);
  document.addEventListener('scroll', some, true);
}

export function limpa() {
  if (alvo && !alvo.isConnected) some();
}

function some() {
  clearTimeout(timer);
  alvo = null;
  $('#dica').classList.remove('ve');
}

function mostra() {
  const texto = alvo.dataset.dica;
  if (!texto) return;
  const el = $('#dica');
  el.textContent = texto;
  el.hidden = false;
  const { x, y } = lugar(el, alvo.getBoundingClientRect());
  el.style.transform = `translate(${Math.round(x)}px, ${Math.round(y)}px)`;
  el.classList.add('ve');
}

function lugar({ offsetWidth: w, offsetHeight: h }, caixa) {
  const direita = window.innerWidth - w - margem;
  const baixo = window.innerHeight - h - margem;
  const meio = caixa.left + caixa.width / 2 - w / 2;
  const cima = caixa.top - h - margem;
  return {
    x: Math.max(margem, Math.min(direita, meio)),
    y: cima >= margem ? cima : Math.min(baixo, caixa.bottom + margem),
  };
}
