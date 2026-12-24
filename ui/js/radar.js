import { arte } from 'badges.js';
import { calmo } from 'base.js';

const volta = Math.PI * 2;
const repouso = -0.62;
const feixe = 0.34;

const anel = 26;
const vao = 22;
const mtexto = 40;
const mbadge = 24;
const apagado = 0.03;
const morta = 60;

const giro = 2.4;
const esfria = 0.6;
const segue = 0.12;
const abertura = 2600;
const maxquadro = 64;

const girando = 0.002;
const morno = 0.02;

const tam = 96;

const lugares = [
  { id: 'premium_tenure_36_month_v2', x: 0.77, y: 0.21 },
  { id: 'staff', x: 0.87, y: 0.33 },
  { id: 'premium_tenure_72_month_v2', x: 0.66, y: 0.1 },
  { id: 'partner', x: 0.93, y: 0.56 },
  { id: 'guild_booster_lvl9', x: 0.82, y: 0.7 },
  { id: 'early_supporter', x: 0.94, y: 0.83 },
  { id: 'bug_hunter_level_2', x: 0.71, y: 0.88 },
  { id: 'active_developer', x: 0.22, y: 0.17 },
  { id: 'hypesquad_house_1', x: 0.08, y: 0.32 },
  { id: 'certified_moderator', x: 0.15, y: 0.53 },
  { id: 'verified_developer', x: 0.06, y: 0.74 },
  { id: 'hypesquad_house_3', x: 0.23, y: 0.8 },
  { id: 'quest_completed', x: 0.36, y: 0.92 },
  { id: 'guild_booster_lvl6', x: 0.37, y: 0.09 },
];

const sprites = new Map();

export class radar {
  #tela;
  #miolo;
  #ctx;
  #abre;
  #desde = null;
  #w = 0;
  #h = 0;
  #meio = { x: 0, y: 0 };
  #pontos = [];
  #badges = [];
  #ang = repouso;
  #alvo = repouso;
  #solto = false;
  #quadro = 0;
  #antes = 0;

  constructor(tela, miolo, abre = false) {
    this.#tela = tela;
    this.#miolo = miolo;
    this.#ctx = tela.getContext('2d');
    this.#abre = abre;

    const olho = new ResizeObserver(() => this.#mede());
    olho.observe(tela);
    olho.observe(miolo);
    window.addEventListener('pointermove', (e) => this.#aponta(e), { passive: true });
  }

  gira(solto) {
    if (this.#solto === solto) return;
    this.#solto = solto;
    this.#desde = null;
    this.#alvo = this.#ang;
    this.#acorda();
  }

  #mede() {
    this.#arruma();
    if (this.#w && this.#abre && !calmo()) {
      this.#abre = false;
      this.#ang = repouso - volta;
      this.#desde = performance.now();
    }
    this.#pinta();
    if (this.#solto || this.#desde !== null) this.#acorda();
  }

  #aponta({ clientX, clientY }) {
    if (this.#solto || calmo() || !this.#tela.offsetParent) return;
    const caixa = this.#tela.getBoundingClientRect();
    const x = clientX - caixa.left - this.#meio.x;
    const y = clientY - caixa.top - this.#meio.y;
    if (Math.hypot(x, y) < morta) return;
    const ang = Math.atan2(y, x);
    const voltas = Math.round((this.#ang - ang) / volta);
    this.#desde = null;
    this.#alvo = ang + voltas * volta;
    this.#acorda();
  }

  #arruma() {
    const { width: w, height: h, left, top } = this.#tela.getBoundingClientRect();
    this.#w = h ? w : 0;
    this.#h = h;
    if (!this.#w) return;

    const escala = window.devicePixelRatio;
    this.#tela.width = Math.round(w * escala);
    this.#tela.height = Math.round(h * escala);
    this.#ctx.setTransform(escala, 0, 0, escala, 0, 0);
    this.#ctx.imageSmoothingQuality = 'high';

    const texto = this.#miolo.getBoundingClientRect();
    this.#meio = { x: texto.left - left + texto.width / 2, y: texto.top - top + texto.height / 2 };
    this.#badges = lugares.map(({ id, x, y }) => this.#fixa(id, x * w, y * h));
    this.#pontos = this.#espalha(texto);
  }

  #fixa(id, x, y) {
    const [dx, dy] = [x - this.#meio.x, y - this.#meio.y];
    const raio = Math.round(Math.hypot(dx, dy) / anel) * anel;
    return { ...this.#poe(Math.atan2(dy, dx), raio), sprite: sprite(id, () => this.#pinta()) };
  }

  #espalha(texto) {
    const alcance = Math.hypot(this.#w, this.#h) / 2;
    const pontos = [];
    for (let raio = anel * 2; raio < alcance; raio += anel) {
      const total = Math.round((volta * raio) / vao);
      const some = 1 - suave(0.5, 1, raio / alcance);
      for (let i = 0; i < total; i++) {
        const p = this.#poe((i / total) * volta + raio, raio);
        p.luz = this.#folga(texto, p) * some;
        if (this.#cabe(p)) pontos.push(p);
      }
    }
    return pontos;
  }

  #poe(ang, raio) {
    const x = this.#meio.x + Math.cos(ang) * raio;
    const y = this.#meio.y + Math.sin(ang) * raio;
    return { ang, x, y, luz: 1, calor: this.#solto ? this.#sobra(ang) : 0 };
  }

  #sobra(ang) {
    const passou = (((this.#ang - ang) % volta) + volta) % volta;
    const segs = (passou / volta) * giro;
    return Math.exp(-segs / esfria);
  }

  #folga({ width: w, height: h }, { x, y }) {
    const dx = (x - this.#meio.x) / (w / 2 + mtexto);
    const dy = (y - this.#meio.y) / (h / 2 + mtexto);
    return suave(1, 1.7, Math.hypot(dx, dy));
  }

  #cabe({ x, y, luz }) {
    const dentro = x >= 0 && y >= 0 && x <= this.#w && y <= this.#h;
    const encosta = (b) => Math.hypot(b.x - x, b.y - y) < mbadge;
    return dentro && luz >= apagado && !this.#badges.some(encosta);
  }

  #acorda() {
    if (this.#quadro || !this.#w || calmo()) return;
    this.#antes = performance.now();
    this.#quadro = requestAnimationFrame((agora) => this.#passo(agora));
  }

  #passo(agora) {
    this.#quadro = 0;
    if (!this.#w) return;
    const segs = Math.min(maxquadro, agora - this.#antes) / 1000;
    const de = this.#ang;
    this.#antes = agora;
    this.#avanca(agora, segs);
    const quente = this.#esquenta(de, segs);
    this.#pinta();
    if (quente || this.#anda()) this.#quadro = requestAnimationFrame((t) => this.#passo(t));
  }

  #avanca(agora, segs) {
    if (this.#desde !== null) {
      const p = Math.min(1, (agora - this.#desde) / abertura);
      this.#ang = repouso - volta * (1 - freia(p));
      if (p === 1) this.#desde = null;
    } else if (this.#solto) {
      this.#ang += (segs / giro) * volta;
      this.#alvo = this.#ang;
    } else {
      this.#ang += (this.#alvo - this.#ang) * (1 - Math.exp(-segs / segue));
    }
  }

  #anda() {
    return this.#solto || this.#desde !== null || Math.abs(this.#alvo - this.#ang) > girando;
  }

  #esquenta(antes, segs) {
    const de = Math.min(antes, this.#ang);
    const ate = Math.max(antes, this.#ang);
    const perde = Math.exp(-segs / esfria);
    let quente = false;
    for (const lista of [this.#pontos, this.#badges]) {
      for (const p of lista) {
        const passa = p.ang + Math.ceil((de - p.ang) / volta) * volta;
        p.calor = passa <= ate ? 1 : p.calor * perde;
        quente ||= p.calor > morno;
      }
    }
    return quente;
  }

  #pinta() {
    if (!this.#w) return;
    this.#ctx.clearRect(0, 0, this.#w, this.#h);
    this.#ctx.fillStyle = '#fff';
    this.#pontos.forEach((p) => this.#ponto(p));
    this.#badges.forEach((b) => this.#badge(b));
    this.#ctx.globalAlpha = 1;
  }

  #ponto(p) {
    const brilho = this.#brilho(p);
    this.#ctx.globalAlpha = p.luz * (0.2 + 0.8 * brilho);
    this.#ctx.beginPath();
    this.#ctx.arc(p.x, p.y, 1 + 0.8 * brilho, 0, volta);
    this.#ctx.fill();
  }

  #badge(b) {
    const { cor, cinza } = b.sprite;
    if (!cor) return;
    const brilho = this.#brilho(b);
    const lado = 28 + 6 * brilho;
    const lugar = [b.x - lado / 2, b.y - lado / 2, lado, lado];
    this.#ctx.globalAlpha = 0.32 * (1 - brilho);
    this.#ctx.drawImage(cinza, ...lugar);
    this.#ctx.globalAlpha = brilho;
    this.#ctx.drawImage(cor, ...lugar);
  }

  #brilho({ ang, calor }) {
    const passou = Math.abs(ang - this.#ang) % volta;
    const longe = Math.min(passou, volta - passou);
    return Math.max(calor, Math.exp(-((longe / feixe) ** 2)));
  }
}

function suave(de, ate, v) {
  const t = Math.min(1, Math.max(0, (v - de) / (ate - de)));
  return t * t * (3 - 2 * t);
}

const freia = (t) => (t < 0.5 ? 4 * t ** 3 : 1 - (2 - 2 * t) ** 3 / 2);

function sprite(id, pronto) {
  const s = sprites.get(id) ?? carrega(id);
  if (!s.cor) s.fila.push(pronto);
  return s;
}

function carrega(id) {
  const s = { cor: null, cinza: null, fila: [] };
  sprites.set(id, s);
  const img = new Image();
  img.onload = () => {
    s.cinza = desenha(img, 'grayscale(1)');
    s.cor = desenha(img, 'none');
    s.fila.forEach((pronto) => pronto());
  };
  img.src = arte(id);
  return s;
}

function desenha(img, filtro) {
  const tela = document.createElement('canvas');
  tela.width = tam;
  tela.height = tam;
  const ctx = tela.getContext('2d');
  ctx.filter = filtro;
  ctx.drawImage(img, 0, 0, tam, tam);
  return tela;
}
