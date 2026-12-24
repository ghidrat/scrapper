import * as avatar from 'avatar.js';
import * as aviso from 'aviso.js';
import * as badges from 'badges.js';
import { $, calmo, clica, curva, esc, manda, rotulo } from 'base.js';
import { est, todos } from 'estado.js';
import * as folha from 'folha.js';
import * as linhas from 'linhas.js';
import * as pecas from 'pecas.js';
import { data, num } from 'texto.js';

export function liga() {
  clica('#ficha', '[data-abre]', (botao) => manda({ type: 'abre', alvo: botao.dataset.abre }));
  clica('#ficha', '[data-copia]', (botao) => aviso.copia(botao.dataset.copia));
  clica('#ficha', '[data-busca]', pede);
}

export function abre(id) {
  folha.abre('perfil');
  est.aberto = id;
  linhas.marca();
  pinta();
  const el = $('#ficha');
  el.scrollTop = 0;
  if (!calmo()) el.animate({ opacity: [0, 1] }, { duration: 320, easing: curva });
}

export function pinta() {
  const m = est.porid.get(est.aberto);
  if (!m || est.folha !== 'perfil') return;
  $('#ficha').innerHTML = `${banner(m)}
    <div class="pcorpo">
      ${avatar.html(m, 'avg')}
      <div class="pnome"><h2>${esc(m.display_name)}</h2>${pecas.selos(m)}</div>
      ${ids(m)}
      ${botoes(m)}
      ${nota(m)}
      ${secao('Badges', lista(m))}
      ${secao('Bio', m.bio && texto(m.bio))}
      ${secao('Conta', pares(conta(m)))}
      ${secao('Conexões', pares(conexoes(m)))}
      ${guilds(m)}
    </div>`;
}

function pede() {
  const m = est.porid.get(est.aberto);
  if (!m || est.pedidos.has(m.id)) return;
  est.pedidos.add(m.id);
  pinta();
  const gid = est.gid === todos ? (m.guild_ids?.[0] ?? '') : est.gid;
  manda({ type: 'perfil', gid, uid: m.id });
}

function banner({ banner_url: url, accent_color: cor }) {
  const estilo = url ? `background-image:url('${esc(url)}')` : fundo(cor);
  return estilo ? `<div class="pbanner" style="${estilo}"></div>` : '';
}

function fundo(cor) {
  return typeof cor === 'number' ? `background-color:#${cor.toString(16).padStart(6, '0')}` : '';
}

function ids({ id, username, discriminator: tag }) {
  const user = `@${esc(username)}`;
  const antiga = tag && tag !== '0' ? `#${esc(tag)}` : '';
  return `<div class="pids">
        <button class="copia" type="button" data-copia="${user}" data-dica="Copiar usuário">${user}${antiga}${pecas.copia}</button>
        <button class="copia cid" type="button" data-copia="${esc(id)}" data-dica="Copiar ID">${esc(id)}${pecas.copia}</button>
      </div>`;
}

function botoes({ id, avatar_hd_url: foto, banner_hd_url: capa }) {
  const link = (url, nome) =>
    url ? `<button class="btn" type="button" data-copia="${esc(url)}">${nome}</button>` : '';
  return `<div class="pacoes">
        <button class="btn" type="button" data-abre="discord://-/users/${esc(id)}">Abrir no Discord</button>
        ${link(foto, 'Link do avatar')}
        ${link(capa, 'Link do banner')}
      </div>`;
}

function nota({ id, enriched, private_profile: privado }) {
  if (privado) return '<p class="pnota">Perfil privado: o Discord não mostra todas as badges.</p>';
  if (enriched) return '';
  const lendo = est.pedidos.has(id);
  return `<div class="pmais">Aqui só estão as badges públicas. O perfil completo mostra também Nitro, boost, bio e conexões.
        <button class="btn" type="button" data-busca${lendo ? ' disabled' : ''}>${lendo ? 'Buscando perfil…' : 'Buscar perfil completo'}</button></div>`;
}

function lista(m) {
  return badges.de(m).map(badge).join('') || '<p class="pnota">Nenhuma badge visível.</p>';
}

function badge(b) {
  const { name, desc, hidden } = b;
  return `<div class="achada${hidden ? ' oculta' : ''}"><img src="${badges.imagem(b)}" alt="" draggable="false"><div><strong>${esc(name)}${hidden ? pecas.selo('Oculta') : ''}</strong>${desc ? `<span>${esc(desc)}</span>` : ''}</div></div>`;
}

function conta(m) {
  const dia = (v) => v && data(v);
  return [
    ['Criada em', dia(m.created_at)],
    ['Entrou no servidor', dia(m.joined_at)],
    ['Nitro desde', dia(m.premium_since)],
    ['Boost desde', dia(m.boosting_since)],
    ['Cargos', m.role_count && num(m.role_count)],
  ];
}

const conexoes = ({ connections }) => connections.map(({ type, name }) => [rotulo('#connFilter', type), name]);

function guilds({ guilds: nomes }) {
  if (!nomes?.length) return '';
  const titulo = nomes.length === 1 ? 'Encontrada em' : `Encontrada em ${nomes.length} servidores`;
  return secao(titulo, texto(nomes.join('\n')));
}

const secao = (titulo, html) => (html ? `<h3>${titulo}</h3>${html}` : '');

const texto = (v) => `<p class="pbio">${esc(v)}</p>`;

function pares(lista) {
  const itens = lista.filter(([, v]) => v).map(([nome, v]) => `<div><dt>${esc(nome)}</dt><dd>${esc(v)}</dd></div>`);
  return itens.length ? `<dl class="dados">${itens.join('')}</dl>` : '';
}
