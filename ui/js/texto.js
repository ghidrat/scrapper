const local = 'pt-BR';
const numeros = new Intl.NumberFormat(local);

export const num = (n) => numeros.format(n);

export const plural = (n, um, varios) => `${num(n)} ${n === 1 ? um : varios}`;

export const hora = (t) => new Date(t).toLocaleTimeString(local, { hour: '2-digit', minute: '2-digit' });

export function ms(v) {
  const t = v ? new Date(v).getTime() : NaN;
  return Number.isFinite(t) ? t : null;
}

export function data(v) {
  const t = ms(v);
  return t === null ? '—' : new Date(t).toLocaleDateString(local);
}

export function longa(v) {
  const t = ms(v);
  return t === null ? '' : new Date(t).toLocaleString(local, { dateStyle: 'long', timeStyle: 'short' });
}

export function tempo(segs) {
  const min = Math.floor(segs / 60);
  if (min === 0) return `~${segs}s`;
  if (min < 60) return `~${min}m ${segs % 60}s`;
  return `~${Math.floor(min / 60)}h ${min % 60}m`;
}
