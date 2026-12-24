import { manda } from 'base.js';

export const todos = '__all__';
export const pagina = 120;

const tudo = { id: todos, name: 'Todos os servidores' };

const parado = () => ({ ativo: false, feitos: 0, total: 0, resta: 0, volta: null, caiu: false, erro: '' });

const vazia = (gid) => ({
  gid,
  membros: [],
  porid: new Map(),
  lendo: gid !== null,
  pronto: false,
  via: null,
  status: '',
  erro: null,
  falhas: [],
  scan: parado(),
  aberto: null,
  pedidos: new Set(),
  buscando: false,
  buscados: new Set(),
  limite: pagina,
  passam: 0,
  sobe: true,
  estreia: true,
});

const padrao = () => ({ aba: 'todos', busca: '', ordem: 'badges' });

const nenhum = () => ({
  selectedBadges: new Set(),
  badgeMatch: 'any',
  onlyHidden: false,
  nickTarget: 'username',
  tam: 'any',
  nickMin: null,
  nickMax: null,
  nickKind: 'any',
  ano: 'any',
  yearMin: null,
  yearMax: null,
  extraGif: false,
  extraClan: false,
  extraBio: false,
  extraCustomAvatar: false,
  connFilter: 'any',
});

export const est = {
  conta: null,
  demo: false,
  guilds: [],
  buscag: '',
  modo: 'normal',
  mostra: 'visible',
  salvos: [],
  folha: null,
  filtros: nenhum(),
  ...padrao(),
  ...vazia(null),
};

export function nova(gid) {
  Object.assign(est, vazia(gid));
}

export function reseta() {
  Object.assign(est, padrao());
}

export function limpa() {
  const { nickTarget } = est.filtros;
  est.filtros = { ...nenhum(), nickTarget };
}

export function inicio() {
  est.limite = pagina;
  est.sobe = true;
}

export function escaneia(feitos, total) {
  est.scan = { ...parado(), ativo: true, feitos, total };
}

export const atual = () => (est.gid === todos ? tudo : est.guilds.find((g) => g.id === est.gid));

export const faltam = () => est.membros.filter((m) => !m.enriched && !m.bot && !m.found).length;

export function soma(membros) {
  for (const m of membros) {
    const tinha = est.porid.get(m.id);
    if (tinha) Object.assign(tinha, m);
    else if ('username' in m) poe(m);
  }
}

export function achadas(membros) {
  let novas = 0;
  for (const m of membros) {
    const tinha = est.porid.get(m.id);
    if (!tinha) {
      poe({ ...m, found: true });
      novas += 1;
    } else if (m.enriched || !tinha.enriched) {
      Object.assign(tinha, m);
    }
  }
  return novas;
}

export function troca(campos) {
  est.pedidos.delete(campos.id);
  const m = est.porid.get(campos.id);
  if (m) Object.assign(m, campos);
}

function poe(m) {
  est.membros.push(m);
  est.porid.set(m.id, m);
}

export function salva() {
  const { modo: speed, mostra: badgeMode, salvos: presets } = est;
  manda({ type: 'salva', prefs: { speed, badgeMode, presets } });
}

export function usa({ speed: modo, badgeMode: mostra, presets: salvos }) {
  Object.assign(est, { modo, mostra, salvos });
}
