import * as abas from 'abas.js';
import { $, $$, clica, esc, ouve } from 'base.js';
import { est, inicio, limpa, pagina, salva } from 'estado.js';
import * as grade from 'grade.js';
import * as lista from 'lista.js';
import * as pecas from 'pecas.js';
import * as prontos from 'prontos.js';
import * as usados from 'usados.js';

const primeiro = 2015;

export function liga() {
  salvos();
  badges();
  apelido();
  ano();
  extras();
  clica('#tags', '[data-tag]', (tag) => {
    usados.tira(tag.dataset.tag);
    mudou();
  });
  clica('#vista', '[data-zera]', () => {
    limpa();
    mudou();
  });
  chips();
  grade.pinta();
}

export function ajusta() {
  const { filtros, mostra } = est;
  $('#ocultas').checked = mostra === 'all';
  $('#soocultas').checked = filtros.onlyHidden;
  pecas.marca('#quais', 'quais', filtros.badgeMatch);
  pecas.marca('#qualnome', 'nome', filtros.nickTarget);
  pecas.marca('#tamanhos', 'tam', filtros.tam);
  pecas.marca('#anos', 'ano', filtros.ano);
  for (const chip of $$('#extras .chip')) pecas.acende(chip, filtros[chip.dataset.extra]);
  for (const id of ['nickMin', 'nickMax', 'yearMin', 'yearMax']) {
    const campo = $(`#${id}`);
    if (campo !== document.activeElement) campo.value = filtros[id] ?? '';
  }
  $('#nickKind').value = filtros.nickKind;
  $('#connFilter').value = filtros.connFilter;
}

export function chips() {
  $('#prontos').innerHTML = prontos.todos().map(html).join('');
}

function mudou() {
  inicio();
  ajusta();
  usados.pinta();
  lista.pinta();
  abas.pinta();
}

function filtra(campos) {
  Object.assign(est.filtros, campos);
  mudou();
}

function html({ name }, i) {
  const nome = esc(name);
  const chip = `<button class="chip" type="button" data-n="${i}">${nome}</button>`;
  if (i < prontos.fixos.length) return chip;
  return `<span class="par">${chip}<button class="chip" type="button" data-apaga="${nome}" aria-label="Apagar ${nome}">${pecas.xis}</button></span>`;
}

function salvos() {
  clica('#prontos', '[data-n]', (chip) => {
    prontos.usa(prontos.todos()[chip.dataset.n]);
    mudou();
  });
  clica('#prontos', '[data-apaga]', (botao) => {
    prontos.apaga(botao.dataset.apaga);
    chips();
    salva();
  });
  ouve('#guardar', 'click', () => pergunta(true));
  ouve('#desistir', 'click', () => pergunta(false));
  ouve('#novo', 'submit', (e) => {
    e.preventDefault();
    const nome = $('#novonome').value.trim();
    if (!nome) return;
    prontos.guarda(nome);
    pergunta(false);
    chips();
    salva();
  });
}

function pergunta(aberta) {
  $('#novo').hidden = !aberta;
  $('#guardar').hidden = aberta;
  $('#novonome').value = '';
  $(aberta ? '#novonome' : '#guardar').focus();
}

function badges() {
  ouve('#ocultas', 'change', (e) => {
    est.mostra = e.target.checked ? 'all' : 'visible';
    est.limite = pagina;
    salva();
    lista.pinta();
    abas.pinta();
  });
  ouve('#soocultas', 'change', (e) => {
    const onlyHidden = e.target.checked;
    if (onlyHidden) est.mostra = 'all';
    filtra({ onlyHidden });
  });
  ouve('#buscab', 'input', (e) => grade.pinta(e.target.value));
  ouve('#desmarcar', 'click', () => filtra({ selectedBadges: new Set(), onlyHidden: false }));
  clica('#quais', '[data-quais]', (botao) => filtra({ badgeMatch: botao.dataset.quais }));
  clica('#grade', '[data-badge]', (botao) => {
    const { badge } = botao.dataset;
    const { selectedBadges } = est.filtros;
    if (!selectedBadges.delete(badge)) selectedBadges.add(badge);
    mudou();
  });
}

function apelido() {
  const le = () =>
    filtra({
      tam: 'custom',
      nickMin: numero('#nickMin', 1),
      nickMax: numero('#nickMax', 1),
      nickKind: $('#nickKind').value,
    });
  ouve('#nickMin', 'input', le);
  ouve('#nickMax', 'input', le);
  ouve('#nickKind', 'change', le);
  clica('#qualnome', '[data-nome]', (botao) => filtra({ nickTarget: botao.dataset.nome }));
  clica('#tamanhos', '[data-tam]', (chip) => {
    const { tam } = chip.dataset;
    filtra({ tam, ...prontos.tamanhos[tam] });
  });
}

function ano() {
  const le = () =>
    filtra({
      ano: 'custom',
      yearMin: numero('#yearMin', primeiro),
      yearMax: numero('#yearMax', primeiro),
    });
  ouve('#yearMin', 'input', le);
  ouve('#yearMax', 'input', le);
  clica('#anos', '[data-ano]', (chip) => {
    const { ano } = chip.dataset;
    filtra({ ano, ...prontos.anos[ano] });
  });
}

function extras() {
  clica('#extras', '[data-extra]', (chip) => {
    const { extra } = chip.dataset;
    filtra({ [extra]: !est.filtros[extra] });
  });
  ouve('#connFilter', 'change', (e) => filtra({ connFilter: e.target.value }));
}

function numero(sel, min) {
  const n = parseInt($(sel).value, 10);
  return n >= min ? n : null;
}
