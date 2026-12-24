import * as aviso from 'aviso.js';
import * as badges from 'badges.js';
import { $, calmo, curva, esc, ouve, quadro } from 'base.js';
import * as cab from 'cab.js';
import * as dica from 'dica.js';
import { est, faltam } from 'estado.js';
import * as filtro from 'filtro.js';
import * as folha from 'folha.js';
import * as linhas from 'linhas.js';
import * as perfil from 'perfil.js';

const mais = 150;
const perto = 320;
const animadas = 14;

export function liga() {
  ouve('#lista', 'scroll', rola, { passive: true });
  ouve('#lista', 'pointermove', segue, { passive: true });
  ouve('#lista', 'click', clique);
  ouve('#lista', 'keydown', tecla);
}

export function pinta() {
  const { gid, erro, lendo, membros } = est;
  if (!gid || erro || (lendo && !membros.length)) return;
  const el = $('#lista');
  const visiveis = filtro.visiveis();
  est.passam = visiveis.length;
  if (visiveis.length === membros.length) est.membros = visiveis;
  if (visiveis.length) linhas.pinta(visiveis.slice(0, est.limite));
  else linhas.esvazia(vazio());
  linhas.marca();
  if (est.sobe) el.scrollTop = 0;
  est.sobe = false;
  if (est.estreia && visiveis.length) {
    est.estreia = false;
    anima([...el.children].slice(0, animadas));
  }
  dica.limpa();
  cab.pinta();
}

export const depois = quadro(pinta);

export const buscavel = () => !est.demo && est.pronto && est.busca.trim().length >= 2;

function anima(linhas) {
  if (calmo()) return;
  const quadros = { opacity: [0, 1], transform: ['translateY(12px)', 'none'] };
  linhas.forEach((el, i) => {
    el.animate(quadros, { duration: 520, delay: i * 32, easing: curva, fill: 'backwards' });
  });
}

function rola({ target: el }) {
  const resta = el.scrollHeight - el.scrollTop - el.clientHeight;
  if (resta > perto || est.passam <= est.limite) return;
  est.limite += mais;
  pinta();
}

function segue({ target, clientX, clientY }) {
  const linha = target.closest('.linha');
  if (!linha) return;
  const caixa = linha.getBoundingClientRect();
  linha.style.setProperty('--mx', `${clientX - caixa.left}px`);
  linha.style.setProperty('--my', `${clientY - caixa.top}px`);
}

function clique({ target }) {
  const id = target.closest('[data-copia]');
  const linha = target.closest('.linha');
  if (id) aviso.copia(id.dataset.copia, 'ID copiado.');
  else if (linha && linha.dataset.id === est.aberto) folha.abre(null);
  else if (linha) perfil.abre(linha.dataset.id);
}

function tecla(e) {
  if (!['Enter', ' '].includes(e.key) || !e.target.matches('.linha')) return;
  e.preventDefault();
  perfil.abre(e.target.dataset.id);
  $('#perfil [data-fecha]').focus();
}

function vazio() {
  const { membros, pronto, buscando, aba, conta } = est;
  if (!membros.length) {
    return pronto ? diz('Nenhuma conta encontrada', 'O servidor não devolveu membros para esta conta.') : '';
  }
  if (buscando) return diz('Buscando no servidor…', 'Consultando o Discord pelo nome ou ID.');
  if (buscavel()) {
    const botao = `<button class="btn" type="button" data-remota>Buscar “${esc(est.busca.trim())}” no servidor</button>`;
    return diz('Nenhuma conta na lista', 'Ela pode estar no servidor sem ter sido carregada.', botao);
  }
  if (aba === 'glitch' && conta.bot) {
    return diz('Nenhum glitch', 'O Discord não libera perfis completos para token de bot.');
  }
  if (aba === 'glitch' && faltam() && !membros.some(badges.glitch)) {
    return diz('Nenhum glitch até agora', 'Ele só aparece depois que o perfil é escaneado.');
  }
  const botao = filtro.total() ? '<button class="btn" type="button" data-zera>Limpar filtros</button>' : '';
  return diz('Nenhuma conta encontrada', 'Nada combina com a busca ou com os filtros.', botao);
}

function diz(titulo, texto, botao = '') {
  return `<div class="nada"><strong>${titulo}</strong>${texto}${botao && `<br>${botao}`}</div>`;
}
