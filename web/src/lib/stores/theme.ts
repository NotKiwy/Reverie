import { writable, get } from 'svelte/store';

export type Theme = 'dark' | 'light';

export const _theme = writable<Theme>('dark');

export function __init_theme() {
  if (typeof localStorage === 'undefined') return;
  const _saved = (localStorage.getItem('theme') as Theme | null) ?? 'dark';
  _theme.set(_saved);
  document.documentElement.setAttribute('data-theme', _saved);
}

export function __toggle_theme() {
  const _next: Theme = get(_theme) === 'dark' ? 'light' : 'dark';

  const _apply = () => {
    localStorage.setItem('theme', _next);
    document.documentElement.setAttribute('data-theme', _next);
    _theme.set(_next);
  };

  if ('startViewTransition' in document) {
    (document as any).startViewTransition(_apply);
  } else {
    _apply();
  }
}
