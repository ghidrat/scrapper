import { $, ouve } from 'base.js';
import { est } from 'estado.js';
import * as linhas from 'linhas.js';
import * as usados from 'usados.js';

export function liga() {
  ouve('#filtrar', 'click', (e) => {
    const teclado = e.detail === 0;
    abre(est.folha === 'filtros' ? null : 'filtros');
    if (est.folha && teclado) $('#filtros [data-fecha]').focus();
  });
  ouve('#folha', 'click', (e) => {
    if (e.target.closest('[data-fecha]')) abre(null);
  });
}

export function abre(qual) {
  if (est.folha === qual) return;
  const dentro = $('#folha').contains(document.activeElement);
  est.folha = qual;
  $('#vista').classList.toggle('dividida', qual !== null);
  $('#folha').inert = qual === null;
  if (qual) {
    $('#filtros').hidden = qual !== 'filtros';
    $('#perfil').hidden = qual !== 'perfil';
  }
  $('#filtrar').setAttribute('aria-expanded', qual === 'filtros');
  usados.pinta();
  if (qual !== 'perfil') larga(dentro && !qual);
}

function larga(foca) {
  const linha = linhas.de(est.aberto);
  est.aberto = null;
  linhas.marca();
  if (foca) (linha ?? $('#filtrar')).focus();
}
