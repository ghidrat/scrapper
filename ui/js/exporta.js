import * as aviso from 'aviso.js';
import * as badges from 'badges.js';
import { $, clica, manda, ouve } from 'base.js';
import { atual, est } from 'estado.js';
import * as filtro from 'filtro.js';
import * as menu from 'menu.js';
import { num, plural } from 'texto.js';

const fim = '\r\n';
const bom = '\uFEFF';
const formula = /(?<=^|[;\t\r\n])(?=[\s"]*[=+\-@\uFF1D\uFF0B\uFF0D\uFF20])/g;

const colunas = {
  id: (m) => m.id,
  username: (m) => m.username,
  display_name: (m) => m.display_name,
  guild_tag: (m) => m.guild_tag,
  created_year: (m) => String(ano(m)),
  joined_at: (m) => m.joined_at,
  nitro_since: (m) => m.premium_since,
  boosting_since: (m) => m.boosting_since,
  badges_count: (m) => badges.de(m).length,
  badges: (m) => nomes(m).join('; '),
  guilds: (m) => m.guilds?.join('; ') ?? atual().name,
};

const formatos = {
  txt: (membros) => membros.map(linha).join(fim),
  csv: (membros) => bom + [Object.keys(colunas).join(), ...membros.map(csv)].join(fim),
  json: (membros) => JSON.stringify(membros, null, 2),
};

export function liga() {
  ouve('#exportar', 'click', quantas);
  clica('#saidas', '[data-tipo]', (botao) => {
    menu.fecha();
    exporta(botao.dataset.tipo);
  });
}

function quantas() {
  const { passam: total } = est;
  const varias = total ? `As ${num(total)} contas da lista` : 'Nenhuma conta na lista';
  $('#quantas').textContent = total === 1 ? 'A conta da lista' : varias;
}

function exporta(tipo) {
  if (tipo === 'pasta') {
    manda({ type: 'abre', alvo: 'exports' });
    return;
  }
  const membros = filtro.visiveis();
  if (!membros.length) aviso.erro('Nenhuma conta para exportar.');
  else if (tipo === 'ids') ids(membros);
  else manda({ type: 'exporta', nome: `${nome()}.${tipo}`, texto: formatos[tipo](membros) });
}

function ids(membros) {
  const texto = membros.map(({ id }) => id).join('\n');
  aviso.copia(texto, `${plural(membros.length, 'ID copiado', 'IDs copiados')}.`);
}

function nome() {
  const guild = atual()
    .name.toLowerCase()
    .replace(/[^a-z0-9]+/g, '_')
    .replace(/^_|_$/g, '');
  const hora = new Date().toISOString().slice(0, 19).replace(/[:T]/g, '-');
  return `${guild || 'scrapper'}_${hora}`;
}

function linha(m) {
  const { id, username, display_name: nome, guild_tag: tag } = m;
  return [id, `@${username}`, tag ? `${nome} [${tag}]` : nome, ano(m), nomes(m).join(', ')].join(' | ');
}

const csv = (m) =>
  Object.values(colunas)
    .map((le) => celula(le(m)))
    .join();

function celula(v) {
  if (typeof v === 'number') return v;
  return `"${(v ?? '').replace(formula, "'").replaceAll('"', '""')}"`;
}

const ano = ({ created_at: data }) => (data ? new Date(data).getUTCFullYear() : '');

const nomes = (m) => badges.de(m).map(({ name, hidden }) => (hidden ? `${name} [oculta]` : name));
