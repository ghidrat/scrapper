import { $, junta } from 'base.js';
import * as cab from 'cab.js';
import { est } from 'estado.js';
import * as filtro from 'filtro.js';
import * as grade from 'grade.js';
import * as pecas from 'pecas.js';
import { num } from 'texto.js';

export function pinta() {
  for (const { aba, total } of conta()) {
    $(`#abas [data-aba="${aba}"] span`).textContent = num(total);
  }
  move();
  if (est.folha === 'filtros') grade.conta();
  cab.pinta();
}

export const depois = junta(pinta, 160);

export function marca() {
  pecas.marca('#abas', 'aba', est.aba);
  move();
}

function conta() {
  const totais = Object.entries(filtro.abas).map(([aba, passa]) => ({ aba, passa, total: 0 }));
  for (const m of est.membros) {
    for (const t of totais) if (t.passa(m)) t.total += 1;
  }
  return totais;
}

function move() {
  pecas.move($('#traco'), $('#abas .on'));
}
