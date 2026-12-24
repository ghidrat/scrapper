import * as avatar from 'avatar.js';
import { $, $$, clica, manda, ouve } from 'base.js';
import { atual, est, faltam, salva } from 'estado.js';
import * as filtro from 'filtro.js';
import * as menu from 'menu.js';
import * as pecas from 'pecas.js';
import { hora, num, plural, tempo } from 'texto.js';

const maxfalhas = 8;

const vias = {
  'gateway-chunk': 'gateway (chunk)',
  gateway: 'gateway',
  members: '/members',
  'members-search': 'members-search',
  channels: 'canais',
  demo: 'demonstração',
};

let pintada = null;

export function liga() {
  ouve('#scan', 'click', escolhe);
  ouve('#parar', 'click', () => {
    $('#parar').disabled = true;
    manda({ type: 'para' });
  });
  ouve('#cache', 'click', () => {
    menu.fecha();
    manda({ type: 'limpa' });
  });
  clica('#ritmos', '[data-modo]', (botao) => {
    ritmo(botao.dataset.modo);
    menu.fecha();
  });
}

export function ritmo(modo) {
  est.modo = modo;
  ajusta();
  salva();
}

export function ajusta() {
  for (const botao of $$('#ritmos [data-modo]')) {
    botao.setAttribute('aria-checked', botao.dataset.modo === est.modo);
  }
}

export function pinta() {
  pecas.barra();
  const guild = atual();
  if (!guild) return;
  $('#nome').textContent = guild.name;
  icone(guild);
  resumo();
  falhas();
  botoes();
}

function escolhe() {
  if (!est.gid || est.scan.ativo || est.lendo) return;
  const membros = filtro.ativo() ? filtro.visiveis() : [];
  if (membros.length && membros.length < est.membros.length) pede(membros);
  else if (faltam()) pede(null);
  else pede(est.membros.filter((m) => m.enriched));
}

function pede(membros) {
  const quais = membros && { uids: membros.map(({ id }) => id), denovo: membros.every((m) => m.enriched) };
  manda({ type: 'scan', gid: est.gid, ...quais });
}

function icone(guild) {
  if (guild === pintada) return;
  pintada = guild;
  avatar.guild($('#icone'), guild, 'gim');
}

function resumo() {
  const { scan, pronto, via } = est;
  const el = $('#resumo');
  el.textContent = scan.ativo ? andamento(scan) : listagem();
  if (scan.ativo || scan.erro) el.dataset.dica = el.textContent;
  else if (pronto && vias[via]) el.dataset.dica = `Lista obtida via ${vias[via]}`;
  else delete el.dataset.dica;
}

function andamento({ feitos, total, resta, volta, caiu }) {
  const lidos = `${num(feitos)} de ${num(total)}`;
  const lento = est.modo === 'slow' ? ', no Lento' : '';
  if (caiu) return `Sem conexão: ${lidos}`;
  if (volta) return `Em pausa até ${hora(volta)}: ${lidos}${lento}`;
  if (feitos >= total || !resta) return `Escaneando ${lidos}`;
  return `Escaneando ${lidos}, faltam ${tempo(resta)}${lento}`;
}

function listagem() {
  const { membros, passam, lendo, status, pronto, scan } = est;
  const contas = plural(membros.length, 'conta', 'contas');
  if (lendo) return junto(`${contas} até agora`, status);
  if (!pronto) return '';
  return junto(parcial() ? `${num(passam)} de ${contas}` : contas, scan.erro);
}

function falhas() {
  const { falhas, pronto } = est;
  const botao = $('#falhas');
  botao.hidden = !pronto || !falhas.length;
  if (botao.hidden) return;
  const linhas = falhas.slice(0, maxfalhas).map(({ nome, msg }) => `${nome}: ${msg}`);
  const outras = falhas.length - linhas.length;
  if (outras) linhas.push(`e mais ${num(outras)}`);
  botao.textContent = `${plural(falhas.length, 'servidor', 'servidores')} com falha`;
  botao.dataset.dica = linhas.join('\n');
}

function botoes() {
  const { scan, lendo, membros } = est;
  const botao = $('#scan');
  botao.textContent = rotulo();
  botao.disabled = lendo || !membros.length;
  botao.hidden = scan.ativo;
  $('#parar').hidden = !scan.ativo;
  $('#ritmo').classList.toggle('forte', !scan.ativo);
}

function rotulo() {
  const { membros, passam } = est;
  if (parcial() && passam) return `Escanear ${num(passam)}`;
  const restam = faltam();
  if (membros.length && !restam) return 'Escanear de novo';
  if (!membros.some((m) => m.enriched)) return 'Escanear perfis';
  return `Escanear ${plural(restam, 'restante', 'restantes')}`;
}

const parcial = () => filtro.ativo() && est.passam < est.membros.length;

const junto = (...partes) => partes.filter(Boolean).join(' · ');
