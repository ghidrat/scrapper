import * as avatar from 'avatar.js';
import { $, $$, clica, esc, manda, ouve } from 'base.js';
import { est, todos } from 'estado.js';
import * as pecas from 'pecas.js';
import { num } from 'texto.js';

const maxnome = 20;

export function liga() {
  ouve('#buscag', 'input', (e) => busca(e.target.value));
  ouve('#limpag', 'click', () => {
    busca('');
    $('#buscag').focus();
  });
  clica('#conta', '#sair', () => manda({ type: 'sai' }));
}

export function conta() {
  const { conta } = est;
  $('#conta').innerHTML = `${avatar.html(conta)}
    <span class="quem"><strong>${esc(conta.display_name)}</strong><span>@${esc(conta.username)}</span></span>
    <button class="ibtn" id="sair" type="button" aria-label="Sair ou trocar de conta" data-dica="Sair ou trocar de conta">
      ${pecas.porta}
    </button>`;
}

export function busca(texto) {
  est.buscag = texto;
  $('#buscag').value = texto;
  $('#limpag').hidden = !texto;
  pinta();
}

export function pinta() {
  const q = est.buscag.trim().toLowerCase();
  const guilds = est.guilds.filter(({ name }) => name.toLowerCase().includes(q));
  $('#todos').hidden = !est.guilds.length || Boolean(q);
  $('#guilds').innerHTML = guilds.map(html).join('') || vazio();
  marca();
}

export function marca() {
  for (const botao of $$('#nav .guild')) {
    const aberta = (botao.dataset.guild ?? todos) === est.gid;
    botao.classList.toggle('on', aberta);
    botao.setAttribute('aria-current', aberta);
  }
  pecas.move($('#fundo'), $('#nav .on'));
}

function html({ id, name, icon_url: icone, owner, members }) {
  const dica = name.length > maxnome ? ` data-dica="${esc(name)}"` : '';
  return `<button class="guild" type="button" data-guild="${esc(id)}"${dica}>
        <span class="gi${icone ? ' foto' : ''}" style="${avatar.cor(id)}">${avatar.foto(icone, name)}</span>
        <span class="gnome">${esc(name)}</span>${owner ? pecas.coroa('Você é o dono') : ''}
        <span class="gn">${members === null ? '' : num(members)}</span>
      </button>`;
}

function vazio() {
  const texto = est.guilds.length ? 'Nenhum servidor com esse nome.' : 'Esta conta não está em nenhum servidor.';
  return `<p class="gnada">${texto}</p>`;
}
