import * as badges from 'badges.js';
import { est } from 'estado.js';
import { ms } from 'texto.js';

export const abas = {
  todos: () => true,
  badges: (m) => badges.de(m).length > 0,
  nitro: (m) => m.premium_since || badges.de(m).some(badges.nitro),
  boost: (m) => m.boosting_since,
  glitch: badges.glitch,
  bots: (m) => m.bot,
};

const filtros = [
  { conta: ({ selectedBadges }) => selectedBadges.size, passa: marcadas },
  { conta: ({ onlyHidden }) => onlyHidden, passa: (m) => m.hidden_badge_count > 0 },
  { conta: pornome, passa: apelido },
  { conta: porano, passa: idade },
  { conta: ({ extraGif }) => extraGif, passa: gif },
  { conta: ({ extraClan }) => extraClan, passa: (m) => m.guild_tag },
  { conta: ({ extraBio }) => extraBio, passa: (m) => m.bio },
  { conta: ({ extraCustomAvatar }) => extraCustomAvatar, passa: (m) => m.custom_avatar },
  { conta: ({ connFilter }) => connFilter !== 'any', passa: conexao },
];

const letras = {
  letters: /^[a-zA-Z]+$/,
  alnum: /^[a-zA-Z0-9]+$/,
  nonalpha: /[^a-zA-Z]/,
};

const ordens = {
  badges: (a, b) => badges.de(b).length - badges.de(a).length,
  nome: () => 0,
  velha: (a, b) => a.created_at - b.created_at,
  nova: (a, b) => b.created_at - a.created_at,
  entrou: (a, b) => ms(b.joined_at) - ms(a.joined_at),
};

const alfabeto = new Intl.Collator('pt-BR', { sensitivity: 'base' }).compare;

export function pornome({ nickMin, nickMax, nickKind }) {
  return nickMin !== null || nickMax !== null || nickKind !== 'any';
}

export function porano({ yearMin, yearMax }) {
  return yearMin !== null || yearMax !== null;
}

export const total = () => filtros.reduce((soma, { conta }) => soma + Number(conta(est.filtros)), 0);

export const ativo = () => est.aba !== 'todos' || est.busca.trim() !== '' || total() > 0;

export function visiveis() {
  const ativos = filtros.filter(({ conta }) => conta(est.filtros));
  const testes = [abas[est.aba], ...ativos.map(({ passa }) => passa)];
  const q = est.busca.trim().toLowerCase();
  if (q) testes.push((m) => texto(m).includes(q));
  const ordena = ordens[est.ordem];
  return est.membros
    .filter((m) => testes.every((passa) => passa(m)))
    .sort((a, b) => ordena(a, b) || alfabeto(a.display_name, b.display_name));
}

function texto({ display_name, username, nick, global_name, id }) {
  return [display_name, username, nick, global_name, id].join(' ').toLowerCase();
}

function marcadas(m) {
  const { selectedBadges, badgeMatch } = est.filtros;
  const lista = badges.de(m);
  let achou = 0;
  for (const id of selectedBadges) if (badges.tem(lista, id)) achou += 1;
  return badgeMatch === 'all' ? achou === selectedBadges.size : achou > 0;
}

function apelido(m) {
  const { nickTarget, nickMin, nickMax, nickKind } = est.filtros;
  const nome = nickTarget === 'display' ? m.display_name : m.username;
  return entre([...nome].length, nickMin, nickMax) && (letras[nickKind]?.test(nome) ?? true);
}

function idade(m) {
  const { yearMin, yearMax } = est.filtros;
  return Boolean(m.created_at) && entre(new Date(m.created_at).getUTCFullYear(), yearMin, yearMax);
}

function conexao({ connections }) {
  const { connFilter } = est.filtros;
  if (connFilter === 'has_any') return connections.length > 0;
  return connections.some(({ type }) => type.toLowerCase() === connFilter);
}

function gif(m) {
  return m.animated_avatar || m.banner_url?.includes('.gif');
}

const entre = (n, min, max) => n >= (min ?? -Infinity) && n <= (max ?? Infinity);
