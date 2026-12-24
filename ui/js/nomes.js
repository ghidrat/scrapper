export const grupos = [
  {
    titulo: 'Nitro',
    badges: {
      premium: 'Nitro (qualquer)',
      premium_tenure_1_month_v2: 'Bronze (1m)',
      premium_tenure_3_month_v2: 'Silver (3m)',
      premium_tenure_6_month_v2: 'Gold (6m)',
      premium_tenure_12_month_v2: 'Platinum (12m)',
      premium_tenure_24_month_v2: 'Diamond (24m)',
      premium_tenure_36_month_v2: 'Emerald (36m)',
      premium_tenure_60_month_v2: 'Ruby (60m)',
      premium_tenure_72_month_v2: 'Opal (72m+)',
    },
  },
  {
    titulo: 'Boost',
    badges: {
      guild_booster_lvl1: 'Boost 1 (1m)',
      guild_booster_lvl2: 'Boost 2 (2m)',
      guild_booster_lvl3: 'Boost 3 (3m)',
      guild_booster_lvl4: 'Boost 4 (6m)',
      guild_booster_lvl5: 'Boost 5 (9m)',
      guild_booster_lvl6: 'Boost 6 (12m)',
      guild_booster_lvl7: 'Boost 7 (15m)',
      guild_booster_lvl8: 'Boost 8 (18m)',
      guild_booster_lvl9: 'Boost 9 (24m)',
    },
  },
  {
    titulo: 'Raras',
    badges: {
      staff: 'Discord Staff',
      partner: 'Partner',
      certified_moderator: 'Certified Mod',
      early_supporter: 'Early Supporter',
      bug_hunter_level_2: 'Bug Hunter Gold',
      bug_hunter_level_1: 'Bug Hunter',
      verified_developer: 'Early Bot Dev',
      hypesquad: 'HypeSquad Events',
    },
  },
  {
    titulo: 'HypeSquad e outras',
    badges: {
      hypesquad_house_1: 'Bravery',
      hypesquad_house_2: 'Brilliance',
      hypesquad_house_3: 'Balance',
      active_developer: 'Active Developer',
      legacy_username: 'Username Antigo',
      quest_completed: 'Quest Completed',
      orb_profile_badge: 'Orbs Apprentice',
      bot_commands: 'Bot Commands',
    },
  },
];

const nomes = new Map(grupos.flatMap(({ badges }) => Object.entries(badges)));

export const nome = (id) => nomes.get(id) ?? id;
