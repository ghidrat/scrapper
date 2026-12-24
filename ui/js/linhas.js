import * as avatar from 'avatar.js';
import * as badges from 'badges.js';
import { $, $$, calmo, curva, esc } from 'base.js';
import { est, todos } from 'estado.js';
import * as pecas from 'pecas.js';
import { data, longa } from 'texto.js';

const maxbadges = 7;

const datas = {
  entrou: { campo: 'joined_at', nome: 'Entrou no servidor em' },
  velha: { campo: 'created_at', nome: 'Conta criada em' },
  nova: { campo: 'created_at', nome: 'Conta criada em' },
};

const molde = document.createElement('template');

let linhas = new Map();

export function pinta(membros) {
  const lista = $('#lista');
  const novas = new Map();
  let vez = lista.firstElementChild;
  for (const m of membros) {
    const linha = atualiza(m);
    novas.set(m.id, linha);
    if (vez === linha.el) vez = vez.nextElementSibling;
    else lista.insertBefore(linha.el, vez);
  }
  while (vez) {
    const sobra = vez;
    vez = vez.nextElementSibling;
    sobra.remove();
  }
  linhas = novas;
}

export function esvazia(html) {
  linhas = new Map();
  $('#lista').innerHTML = html;
}

export const de = (id) => linhas.get(id)?.el;

export function marca() {
  for (const el of $$('#lista .aberta')) el.classList.remove('aberta');
  de(est.aberto)?.classList.add('aberta');
}

function atualiza(m) {
  const novo = html(m);
  const linha = linhas.get(m.id);
  if (!linha) return { html: novo, el: monta(novo) };
  if (linha.html !== novo) {
    troca(linha.el, monta(novo));
    linha.html = novo;
  }
  return linha;
}

function troca(el, novo) {
  const antes = new Set($$('.badge', el).map((b) => b.dataset.badge));
  el.setAttribute('aria-label', novo.getAttribute('aria-label'));
  el.replaceChildren(...novo.childNodes);
  if (calmo()) return;
  for (const b of $$('.badge', el)) {
    if (antes.has(b.dataset.badge)) continue;
    b.animate({ opacity: 0, transform: 'scale(0.3)', offset: 0 }, { duration: 460, easing: curva });
  }
}

function monta(html) {
  molde.innerHTML = html;
  return molde.content.firstElementChild;
}

function html(m) {
  const id = esc(m.id);
  const nome = esc(m.display_name);
  return `<article class="linha" data-id="${id}" tabindex="0" role="button" aria-label="${nome}">
    ${avatar.html(m)}
    <div>
      <div class="lnome"><span>${nome}</span>${pecas.selos(m)}${m.system ? pecas.selo('Sistema') : ''}</div>
      <div class="lsub"><span>@${esc(m.username)}</span>${guilds(m)}<button class="lid" type="button" data-copia="${id}" data-dica="Copiar ID">${id}</button></div>
    </div>
    <div class="badges">${badges.html(badges.de(m), maxbadges)}</div>
    ${quando(m)}
  </article>`;
}

function guilds({ guilds: nomes }) {
  if (est.gid !== todos || !nomes?.length) return '';
  const [primeiro] = nomes;
  const outros = nomes.length - 1;
  if (!outros) return `<span>${esc(primeiro)}</span>`;
  return `<span data-dica="${esc(nomes.join('\n'))}">${esc(primeiro)} +${outros}</span>`;
}

function quando(m) {
  const tipo = datas[est.ordem];
  const v = tipo && m[tipo.campo];
  if (!v) return '';
  return `<time class="ldata" data-dica="${tipo.nome} ${esc(longa(v))}">${esc(data(v))}</time>`;
}
