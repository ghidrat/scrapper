import * as abas from 'abas.js';
import * as avatar from 'avatar.js';
import { $, junta } from 'base.js';
import { atual, est, nova } from 'estado.js';
import * as folha from 'folha.js';
import * as lista from 'lista.js';
import * as pecas from 'pecas.js';
import { radar } from 'radar.js';

let ondas = null;

export function liga() {
  ondas = new radar($('#pradar'), $('#pmiolo'));
}

export function comeca(gid) {
  if (est.folha === 'perfil') folha.abre(null);
  nova(gid);
}

export function pinta() {
  const guild = atual();
  const espera = Boolean(guild) && est.lendo && !est.membros.length;
  const aberta = Boolean(guild) && !espera;
  $('#palco').hidden = aberta;
  $('#vista').hidden = !aberta;
  $('#vazio').hidden = Boolean(guild);
  $('#lendo').hidden = !espera;
  ondas.gira(espera);
  if (espera) lendo(guild);
  if (aberta) mostra();
  else pecas.barra();
}

export const depois = junta(() => {
  lista.pinta();
  abas.pinta();
}, 240);

function lendo(guild) {
  avatar.guild($('#lendo .gi'), guild, 'gig');
  $('#lendo h2').textContent = guild.name;
  $('#lendo p').textContent = est.status || 'Lendo a lista de membros…';
}

function mostra() {
  const falhou = Boolean(est.erro);
  $('#erro').hidden = !falhou;
  $('#motivo').textContent = est.erro ?? '';
  for (const parte of ['#corpo', '#abas', '.acoes']) $(parte).hidden = falhou;
  lista.pinta();
  abas.pinta();
}
