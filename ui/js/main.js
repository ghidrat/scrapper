import * as avatar from 'avatar.js';
import { manda } from 'base.js';
import * as busca from 'busca.js';
import * as cab from 'cab.js';
import * as dica from 'dica.js';
import { recebe } from 'eventos.js';
import * as exporta from 'exporta.js';
import * as folha from 'folha.js';
import * as guild from 'guild.js';
import * as janela from 'janela.js';
import * as lado from 'lado.js';
import * as lista from 'lista.js';
import * as login from 'login.js';
import * as menu from 'menu.js';
import * as painel from 'painel.js';
import * as perfil from 'perfil.js';
import * as rota from 'rota.js';

janela.liga();
dica.liga();
avatar.liga();
menu.liga();
login.liga();
lado.liga();
rota.liga();
guild.liga();
cab.liga();
busca.liga();
lista.liga();
folha.liga();
painel.liga();
perfil.liga();
exporta.liga();

document.addEventListener('keydown', (e) => {
  if (e.key === 'Escape' && !menu.sai()) folha.abre(null);
});

window.recebe = recebe;
manda({ type: 'prefs' });
