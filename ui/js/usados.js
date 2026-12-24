import { $, $$, esc, rotulo } from 'base.js';
import { est } from 'estado.js';
import * as filtro from 'filtro.js';
import * as grade from 'grade.js';
import * as nomes from 'nomes.js';
import * as pecas from 'pecas.js';

const maxbadges = 3;

const tipos = {
  letters: 'só letras',
  alnum: 'letras/números',
  nonalpha: 'c/ núm. ou símb.',
};

let tags = [];

export function pinta() {
  const { selectedBadges, onlyHidden } = est.filtros;
  const aberto = est.folha === 'filtros';
  const total = filtro.total();
  $('#nfiltros').textContent = total;
  $('#nfiltros').hidden = !total;
  $('#zerar').hidden = !total;
  $('#desmarcar').hidden = !selectedBadges.size && !onlyHidden;

  tags = monta();
  $('#usados').hidden = !tags.length || aberto;
  $('#tags').innerHTML = tags.map(html).join('');
  $('#usados [data-zera]').hidden = tags.length < 2;
  if (aberto) grade.conta();
}

export function tira(i) {
  Object.assign(est.filtros, tags[i].sem);
}

function monta() {
  const { filtros } = est;
  const tags = marcadas(filtros.selectedBadges);
  if (filtros.onlyHidden) tags.push({ nome: 'Com badge oculta', sem: { onlyHidden: false } });
  if (filtro.pornome(filtros)) {
    const sem = { tam: 'any', nickMin: null, nickMax: null, nickKind: 'any' };
    tags.push({ nome: apelido(filtros), sem });
  }
  if (filtro.porano(filtros)) {
    tags.push({ nome: ano(filtros), sem: { ano: 'any', yearMin: null, yearMax: null } });
  }
  for (const chip of $$('#extras .chip')) {
    const { extra } = chip.dataset;
    if (filtros[extra]) tags.push({ nome: chip.textContent, sem: { [extra]: false } });
  }
  if (filtros.connFilter !== 'any') {
    tags.push({ nome: conexao(filtros.connFilter), sem: { connFilter: 'any' } });
  }
  return tags;
}

function marcadas(ids) {
  if (ids.size > maxbadges) {
    return [{ nome: `${ids.size} badges`, sem: { selectedBadges: new Set() } }];
  }
  return [...ids].map((id) => {
    const outras = [...ids].filter((outra) => outra !== id);
    return { nome: nomes.nome(id), sem: { selectedBadges: new Set(outras) } };
  });
}

function html({ nome }, i) {
  const texto = esc(nome);
  return `<button class="chip tag" type="button" data-tag="${i}" aria-label="Tirar o filtro ${texto}">${texto}${pecas.xis}</button>`;
}

function apelido({ nickTarget, nickMin, nickMax, nickKind }) {
  const tam = nickMin !== null || nickMax !== null;
  const partes = [tam && `${faixa(nickMin, nickMax)} chars`, tipos[nickKind]];
  return `${nickTarget === 'display' ? 'Nome' : '@user'}: ${partes.filter(Boolean).join(', ')}`;
}

function ano({ yearMin, yearMax }) {
  const fechado = yearMin !== null && yearMax !== null;
  return `Ano${fechado ? ':' : ''} ${faixa(yearMin, yearMax)}`;
}

function conexao(qual) {
  return qual === 'has_any' ? 'Com conexão' : `Conexão: ${rotulo('#connFilter', qual)}`;
}

function faixa(min, max) {
  if (min === null) return `≤ ${max}`;
  if (max === null) return `≥ ${min}`;
  return min === max ? `${min}` : `${min}–${max}`;
}
