<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { _authed, _usr } from '$lib/stores/user';

  onMount(() => {
    if (!$_authed) goto('/login');
  });
</script>

<div class="page">
  <header>
    <h1>Profile</h1>
  </header>

  {#if $_usr}
    <div class="card">
      <div class="avatar">{$_usr.username[0].toUpperCase()}</div>
      <div class="info">
        <p class="uname">{$_usr.username}</p>
        <p class="email">{$_usr.email}</p>
      </div>
    </div>
  {/if}
</div>

<style>
  .page {
    max-width: 680px;
    margin: 0 auto;
    padding: 44px 32px 80px;
  }

  header { margin-bottom: 28px; }

  header h1 {
    font-size: 28px;
    font-weight: 400;
  }

  .card {
    display: flex;
    align-items: center;
    gap: 18px;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 14px;
    padding: 24px 24px;
    box-shadow: var(--card-shadow);
  }

  .avatar {
    width: 56px;
    height: 56px;
    border-radius: 14px;
    background: var(--surface2);
    border: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: center;
    font-family: var(--font-ui);
    font-size: 22px;
    color: var(--text);
    flex-shrink: 0;
  }

  .uname {
    font-family: var(--font-ui);
    font-size: 18px;
    color: var(--text);
    margin-bottom: 4px;
  }

  .email {
    font-family: var(--font-ui);
    font-size: 14px;
    color: var(--muted);
  }
</style>
