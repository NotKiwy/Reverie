<script lang="ts">
  import { goto } from '$app/navigation';
  import { page } from '$app/stores';
  import { __set_auth } from '$lib/stores/user';
  import { api } from '$lib/api';
  import { onMount } from 'svelte';

  onMount(async () => {
    const _tok     = $page.url.searchParams.get('access_token');
    const _refresh = $page.url.searchParams.get('refresh_token');

    if (_tok && _refresh) {
      localStorage.setItem('access_token', _tok);
      localStorage.setItem('refresh_token', _refresh);
      try {
        const _me = await api.users.me();
        __set_auth(_tok, _refresh, { id: _me.id, username: _me.username, email: _me.email });
      } catch {
        __set_auth(_tok, _refresh, { id: '', username: '', email: '' });
      }
      goto('/');
    } else {
      goto('/login');
    }
  });
</script>

<div class="page">
  <p>Входим…</p>
</div>

<style>
  .page {
    min-height: calc(100dvh - 64px);
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--muted);
    font-style: italic;
    font-size: 18px;
  }
</style>
