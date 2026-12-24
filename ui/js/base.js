const trocas = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' };
const parado = window.matchMedia('(prefers-reduced-motion: reduce)');

export const demo = Boolean(window.emdemo);
export const curva = 'cubic-bezier(0.22, 1, 0.36, 1)';
export const calmo = () => parado.matches;

export const $ = (sel, raiz = document) => raiz.querySelector(sel);
export const $$ = (sel, raiz = document) => Array.from(raiz.querySelectorAll(sel));
export const esc = (v) => String(v ?? '').replace(/[&<>"']/g, (c) => trocas[c]);

export const manda = (msg) => window.ipc.postMessage(JSON.stringify(msg));
export const ouve = (sel, tipo, faz, opcoes) => $(sel).addEventListener(tipo, faz, opcoes);

export function clica(sel, alvo, faz) {
  ouve(sel, 'click', (e) => {
    const el = e.target.closest(alvo);
    if (el) faz(el);
  });
}

export function rotulo(sel, valor) {
  const opcao = $$('option', $(sel)).find((o) => o.value === valor.toLowerCase());
  return opcao ? opcao.textContent : valor;
}

export function junta(faz, espera) {
  let timer = null;
  return () => {
    timer ??= setTimeout(() => {
      timer = null;
      faz();
    }, espera);
  };
}

export function quadro(faz) {
  let pedido = false;
  return () => {
    if (pedido) return;
    pedido = true;
    requestAnimationFrame(() => {
      pedido = false;
      faz();
    });
  };
}
