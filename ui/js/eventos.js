import * as abas from 'abas.js';
import * as aviso from 'aviso.js';
import { $ } from 'base.js';
import * as cab from 'cab.js';
import * as casa from 'casa.js';
import { achadas, escaneia, est, soma, todos, troca, usa } from 'estado.js';
import * as folha from 'folha.js';
import * as guild from 'guild.js';
import * as janela from 'janela.js';
import * as lista from 'lista.js';
import * as login from 'login.js';
import * as painel from 'painel.js';
import * as perfil from 'perfil.js';
import { num, plural } from 'texto.js';

const eventos = {
  janela: ({ maxi }) => janela.maxi(maxi),
  prefs: ({ prefs }) => prefere(prefs),
  cola: ({ texto }) => login.cola(texto),
  copiou: aviso.copiou,
  salvou: ({ nome }) => aviso.diz(`Salvo em exports/${nome}`),
  erro: ({ msg }) => aviso.erro(msg),
  limpou: () => aviso.diz('Cache de perfis limpo.'),

  fase: ({ fase }) => login.fase(fase),
  entrou: casa.entra,
  recusou: ({ msg }) => login.falha(msg),
  saiu: casa.sai,

  comecou: aberta(recomeca),
  status: aberta(status),
  membros: aberta(chegam),
  campos: aberta(mudam),
  pronto: aberta(pronto),
  falhou: aberta(falhou),
  achados: aberta(achou),

  perfil: chegou,
  semperfil,

  scan: aberta(scan),
  anda: aberta(anda),
  scanerro: aberta(scanerro),
  scanfim: aberta(scanfim),
  freio: freia,
};

export const recebe = (ev) => eventos[ev.type](ev);

function aberta(faz) {
  return (ev) => {
    if (ev.gid === est.gid) faz(ev);
  };
}

function prefere(prefs) {
  usa(prefs);
  cab.ajusta();
  painel.ajusta();
  painel.chips();
}

function recomeca() {
  guild.comeca(est.gid);
  guild.pinta();
}

function status({ msg }) {
  est.status = msg;
  if (est.membros.length) cab.pinta();
  else guild.pinta();
}

function chegam({ membros }) {
  const primeiros = !est.membros.length;
  soma(membros);
  if (primeiros && est.membros.length) {
    guild.pinta();
    return;
  }
  lista.depois();
  abas.depois();
}

function mudam({ campos }) {
  campos.forEach(troca);
  if (campos.some(({ id }) => id === est.aberto)) perfil.pinta();
  guild.depois();
}

function pronto({ via, falhas }) {
  Object.assign(est, { lendo: false, pronto: true, via, falhas });
  guild.pinta();
  perfil.pinta();
}

function falhou({ msg }) {
  Object.assign(est, { lendo: false, erro: msg });
  folha.abre(null);
  guild.pinta();
}

function achou({ membros }) {
  est.buscando = false;
  const novas = achadas(membros);
  if (novas) aviso.diz(`${plural(novas, 'conta encontrada', 'contas encontradas')} no servidor.`);
  lista.pinta();
  abas.pinta();
}

function chegou({ gid, campos }) {
  if (gid !== est.gid && est.gid !== todos) return;
  troca(campos);
  if (!est.porid.has(campos.id)) return;
  if (campos.id === est.aberto) perfil.pinta();
  lista.depois();
  abas.depois();
}

function semperfil({ uid, msg }) {
  est.pedidos.delete(uid);
  perfil.pinta();
  aviso.erro(msg);
}

function scan({ lidos, total }) {
  escaneia(lidos, total);
  $('#parar').disabled = false;
  cab.pinta();
}

function anda({ feitos, total, resta, volta, caiu }) {
  Object.assign(est.scan, { feitos, total, resta, volta, caiu });
  cab.pinta();
}

function scanerro({ msg }) {
  est.scan.erro = msg;
  aviso.erro(msg);
  cab.pinta();
}

function scanfim({ feitos, total, parou }) {
  est.scan.ativo = false;
  cab.pinta();
  abas.depois();
  perfil.pinta();
  aviso.diz(parou ? 'Escaneamento parado.' : `Perfis escaneados: ${num(feitos)} de ${num(total)}.`);
}

function freia() {
  cab.ritmo('slow');
  aviso.erro('O Discord pediu uma pausa longa. Depois dela o escaneamento continua no ritmo Lento.');
}
