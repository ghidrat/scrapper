import { clica, manda, ouve } from 'base.js';
import * as busca from 'busca.js';
import { est, limpa, reseta, todos } from 'estado.js';
import * as guild from 'guild.js';
import * as lado from 'lado.js';
import * as painel from 'painel.js';
import * as usados from 'usados.js';

export function liga() {
  clica('#nav', '[data-guild]', (botao) => abre(botao.dataset.guild));
  ouve('#todos', 'click', tudo);
  ouve('#denovo', 'click', () => {
    if (est.gid === todos) tudo();
    else abre(est.gid);
  });
  ouve('#atualiza', 'click', () => pede(est.gid));
}

export function abre(gid) {
  guild.comeca(gid);
  reseta();
  limpa();
  busca.ajusta();
  painel.ajusta();
  usados.pinta();
  mostra();
  pede(gid);
}

function tudo() {
  guild.comeca(todos);
  mostra();
  pede(todos);
}

function mostra() {
  lado.marca();
  guild.pinta();
}

const pede = (gid) => manda(gid === todos ? { type: 'todos' } : { type: 'guild', gid });
