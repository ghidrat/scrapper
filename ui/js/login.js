import * as aviso from 'aviso.js';
import { $, demo, manda, ouve } from 'base.js';
import { est } from 'estado.js';
import { radar } from 'radar.js';

const controles = ['#token', '#olho', '#colar', '#entrar', '#verdemo'];

const fases = {
  props: 'Preparando cliente…',
  gate: 'Conectando via WebSocket…',
  conta: 'Verificando conta…',
  perfil: 'Lendo perfil…',
  guilds: 'Carregando servidores…',
};

let ondas = null;
let padrao = '';
let ocupado = false;

export function liga() {
  ondas = new radar($('#radar'), $('#miolo'), true);
  padrao = $('#nota').textContent;
  ouve('#form', 'submit', (e) => {
    e.preventDefault();
    entra($('#token').value.trim());
  });
  ouve('#verdemo', 'click', () => entra('demo'));
  ouve('#olho', 'click', mostra);
  ouve('#colar', 'click', () => manda({ type: 'cola' }));
  ouve('#token', 'input', () => nota(padrao));
  $('#token').focus();
  if (demo) inicia();
}

export function ocupa(on) {
  ocupado = on;
  for (const sel of controles) $(sel).disabled = on;
  nota(on ? 'Verificando conta…' : padrao);
  ondas.gira(on);
}

export function fase(qual) {
  if (ocupado) nota(fases[qual] ?? 'Verificando…');
}

export function falha(msg) {
  ocupa(false);
  erro(msg);
}

export function cola(texto) {
  const token = texto.trim();
  if (!token) {
    aviso.erro('A área de transferência está vazia.');
    return;
  }
  poe(token);
  nota(padrao);
}

export function poe(token) {
  $('#token').value = token;
  $('#token').focus();
}

function entra(token) {
  if (!token) {
    erro('Cole o token da conta primeiro.');
    return;
  }
  ocupa(true);
  manda({ type: 'entra', token });
}

function inicia() {
  $('#token').value = 'demo';
  setTimeout(() => {
    if (!ocupado && !est.conta) entra('demo');
  }, 320);
}

function mostra() {
  const on = $('#token').type === 'password';
  $('#token').type = on ? 'text' : 'password';
  $('#form').classList.toggle('ve', on);
  $('#olho').setAttribute('aria-pressed', on);
}

function nota(texto) {
  $('#nota').textContent = texto;
  $('#nota').classList.remove('err');
}

function erro(texto) {
  $('#nota').textContent = texto;
  $('#nota').classList.add('err');
  $('#token').focus();
}
