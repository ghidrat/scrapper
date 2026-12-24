import { est, limpa } from 'estado.js';
import * as filtro from 'filtro.js';

export const tamanhos = {
  any: { nickMin: null, nickMax: null, nickKind: 'any' },
  '2l': { nickMin: 2, nickMax: 2, nickKind: 'letters' },
  '3l': { nickMin: 3, nickMax: 3, nickKind: 'letters' },
  '4l': { nickMin: 4, nickMax: 4, nickKind: 'letters' },
  '2c': { nickMin: 2, nickMax: 2, nickKind: 'any' },
  '3c': { nickMin: 3, nickMax: 3, nickKind: 'any' },
  '4c': { nickMin: 4, nickMax: 4, nickKind: 'any' },
  le3: { nickMin: 1, nickMax: 3, nickKind: 'any' },
};

export const anos = {
  any: { yearMin: null, yearMax: null },
  2015: { yearMin: 2015, yearMax: 2015 },
  2016: { yearMin: 2016, yearMax: 2016 },
  2017: { yearMin: 2017, yearMax: 2017 },
  2018: { yearMin: 2018, yearMax: 2018 },
  le2017: { yearMin: 2015, yearMax: 2017 },
  le2019: { yearMin: 2015, yearMax: 2019 },
};

export const fixos = [
  {
    name: 'Raros',
    badgeMode: 'all',
    selectedBadges: [
      'staff',
      'partner',
      'certified_moderator',
      'early_supporter',
      'bug_hunter_level_2',
      'bug_hunter_level_1',
      'verified_developer',
    ],
  },
  { name: 'Nicks 2–3L', nickTarget: 'username', nickMin: 2, nickMax: 3, nickKind: 'letters' },
  {
    name: 'Nitro 24m+',
    badgeMode: 'all',
    selectedBadges: [
      'premium_tenure_24_month_v2',
      'premium_tenure_36_month_v2',
      'premium_tenure_60_month_v2',
      'premium_tenure_72_month_v2',
    ],
  },
  {
    name: 'Boost 6m+',
    badgeMode: 'all',
    selectedBadges: [
      'guild_booster_lvl4',
      'guild_booster_lvl5',
      'guild_booster_lvl6',
      'guild_booster_lvl7',
      'guild_booster_lvl8',
      'guild_booster_lvl9',
    ],
  },
  { name: 'OG ≤2017', yearMin: 2015, yearMax: 2017 },
  { name: 'Com ocultas', badgeMode: 'all', onlyHidden: true },
];

export const todos = () => [...fixos, ...est.salvos];

export function usa({ badgeMode, selectedBadges, ...pronto }) {
  limpa();
  const { filtros } = est;
  for (const chave of Object.keys(filtros)) filtros[chave] = pronto[chave] || filtros[chave];
  filtros.selectedBadges = new Set(selectedBadges);
  if (filtro.pornome(filtros)) filtros.tam = 'custom';
  if (filtro.porano(filtros)) filtros.ano = 'custom';
  est.mostra = badgeMode || est.mostra;
}

export function guarda(name) {
  const { selectedBadges, tam, ano, ...filtros } = est.filtros;
  apaga(name);
  est.salvos.push({ name, badgeMode: est.mostra, selectedBadges: [...selectedBadges], ...filtros });
}

export function apaga(nome) {
  est.salvos = est.salvos.filter(({ name }) => name !== nome);
}
