import * as aviso from 'aviso.js';
import { $, demo } from 'base.js';
import * as busca from 'busca.js';
import { est, limpa, reseta } from 'estado.js';
import * as folha from 'folha.js';
import * as guild from 'guild.js';
import * as lado from 'lado.js';
import * as login from 'login.js';
import * as painel from 'painel.js';
import * as rota from 'rota.js';
import * as usados from 'usados.js';

export function entra({ conta, guilds, demo: teste = false, aviso: msg }) {
  login.ocupa(false);
  Object.assign(est, { conta, guilds, demo: teste });
  reseta();
  guild.comeca(null);
  busca.ajusta();
  mostra(true);
  lado.conta();
  lado.busca('');
  guild.pinta();
  if (msg) aviso.erro(msg);
  if (demo) setTimeout(primeira, 220);
}

export function sai() {
  login.ocupa(false);
  Object.assign(est, { conta: null, guilds: [], demo: false });
  folha.abre(null);
  guild.comeca(null);
  reseta();
  limpa();
  busca.ajusta();
  painel.ajusta();
  usados.pinta();
  mostra(false);
  lado.pinta();
  guild.pinta();
  login.poe('');
}

function mostra(on) {
  $('#login').hidden = on;
  $('#casa').hidden = !on;
  $('#demo').hidden = !on || !est.demo;
}

function primeira() {
  const [guild] = est.guilds;
  if (guild && !est.gid) rota.abre(guild.id);
}
