import { writable, derived } from 'svelte/store';

export interface User {
  id: string;
  username: string;
  email: string;
  avatar_url?: string;
}

export const _usr  = writable<User | null>(null);
export const _tok  = writable<string | null>(null);
export const _authed = derived(_usr, u => u !== null);

export function __set_auth(tok: string, refresh: string, usr: User) {
  localStorage.setItem('access_token', tok);
  localStorage.setItem('refresh_token', refresh);
  localStorage.setItem('user', JSON.stringify(usr));
  _tok.set(tok);
  _usr.set(usr);
}

export function __clear_auth() {
  localStorage.removeItem('access_token');
  localStorage.removeItem('refresh_token');
  localStorage.removeItem('user');
  _tok.set(null);
  _usr.set(null);
}

export function __init_auth() {
  if (typeof localStorage === 'undefined') return;
  const _t = localStorage.getItem('access_token');
  const _u = localStorage.getItem('user');
  if (_t && _u) {
    try {
      _tok.set(_t);
      _usr.set(JSON.parse(_u) as User);
    } catch { __clear_auth(); }
  }
}
