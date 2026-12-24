import * as abas from 'abas.js';
import { $, clica, manda, ouve } from 'base.js';
import { est, inicio } from 'estado.js';
import * as filtro from 'filtro.js';
import * as lista from 'lista.js';

const espera = 420;
const id = /^\d{17,20}$/;

let timer = null;

export function liga() {
  clica('#abas', '.aba', (el) => {
    est.aba = el.dataset.aba;
    inicio();
    abas.marca();
    lista.pinta();
  });
  ouve('#ordem', 'change', (e) => {
    est.ordem = e.target.value;
    inicio();
    lista.pinta();
  });
  ouve('#busca', 'input', (e) => busca(e.target.value));
  ouve('#limpa', 'click', () => {
    busca('');
    $('#busca').focus();
  });
  clica('#lista', '[data-remota]', pede);
}

export function ajusta() {
  campo();
  $('#ordem').value = est.ordem;
  abas.marca();
}

function campo() {
  $('#busca').value = est.busca;
  $('#limpa').hidden = !est.busca;
}

function busca(texto) {
  clearTimeout(timer);
  est.busca = texto;
  est.buscando = false;
  inicio();
  campo();
  lista.depois();
  if (lista.buscavel()) timer = setTimeout(falta, espera);
}

function falta() {
  const q = est.busca.trim();
  const listada = id.test(q) ? est.porid.has(q) : filtro.visiveis().length > 0;
  if (lista.buscavel() && !listada && !est.buscados.has(q.toLowerCase())) pede();
}

function pede() {
  const texto = est.busca.trim();
  est.buscados.add(texto.toLowerCase());
  est.buscando = true;
  lista.pinta();
  manda({ type: 'busca', gid: est.gid, texto });
}
