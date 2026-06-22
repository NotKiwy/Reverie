<script lang="ts">
  import { Compass, Plus, Sun, Moon, User } from 'lucide-svelte';
  import Logo from '$lib/components/ui/Logo.svelte';
  import { _authed, _usr } from '$lib/stores/user';
  import { _theme, __toggle_theme } from '$lib/stores/theme';
  import { page } from '$app/stores';

  let { children } = $props();

  const _nav = [
    { href: '/',        label: 'Browse',  icon: Compass },
    { href: '/profile', label: 'Profile', icon: User    },
  ];

  function __active(href: string) {
    if (href === '/') return $page.url.pathname === '/';
    return $page.url.pathname.startsWith(href);
  }
</script>

<div class="shell">
  <aside class="sidebar">
    <a href="/" class="logo-link">
      <Logo size={118} />
    </a>

    <nav>
      {#each _nav as item}
        <a href={item.href} class="nav-item" class:active={__active(item.href)}>
          <item.icon size={17} strokeWidth={1.6} />
          <span>{item.label}</span>
        </a>
      {/each}
    </nav>

    <div class="sidebar-foot">
      {#if $_authed}
        <div class="user-row">
          <div class="avatar">{($_usr?.username ?? '?')[0].toUpperCase()}</div>
          <span class="username">{$_usr?.username}</span>
          <button class="icon-btn" onclick={__toggle_theme} title="Toggle theme">
            {#if $_theme === 'dark'}
              <Sun size={15} strokeWidth={1.6} />
            {:else}
              <Moon size={15} strokeWidth={1.6} />
            {/if}
          </button>
        </div>
        <a href="/room/new" class="btn-new-room">
          <Plus size={14} strokeWidth={2.2} />
          New room
        </a>
      {:else}
        <div class="user-row unauthed">
          <a href="/login" class="btn-ghost">Sign in</a>
          <a href="/register" class="btn-register">Register</a>
          <button class="icon-btn" onclick={__toggle_theme} title="Toggle theme">
            {#if $_theme === 'dark'}
              <Sun size={15} strokeWidth={1.6} />
            {:else}
              <Moon size={15} strokeWidth={1.6} />
            {/if}
          </button>
        </div>
      {/if}
    </div>
  </aside>

  <main>
    {@render children()}
  </main>
</div>

<style>
  .shell {
    display: flex;
    min-height: 100dvh;
  }

  /* ── sidebar ── */
  .sidebar {
    width: 252px;
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    border-right: 1px solid var(--border);
    position: sticky;
    top: 0;
    height: 100dvh;
    padding: 24px 14px 20px;
    background: var(--sidebar-bg);
    font-family: var(--font-ui);
    transition: background 0.2s;
  }

  .logo-link {
    display: flex;
    align-items: center;
    margin-bottom: 14px;
    opacity: 0.88;
    transition: opacity 0.15s;
    padding-left: 6px;
  }
  .logo-link:hover { opacity: 1; }

  nav {
    display: flex;
    flex-direction: column;
    gap: 2px;
    flex: 1;
  }

  .nav-item {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 9px 12px;
    border-radius: 8px;
    font-size: 15px;
    letter-spacing: 0.01em;
    color: var(--muted);
    transition: color 0.15s, background 0.15s;
  }
  .nav-item:hover  { color: var(--text); background: var(--surface); }
  .nav-item.active { color: var(--text); background: var(--surface2); }

  /* ── foot ── */
  .sidebar-foot {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding-top: 12px;
  }

  .user-row {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 4px 2px;
  }

  .avatar {
    width: 32px;
    height: 32px;
    border-radius: 8px;
    background: var(--surface2);
    border: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: center;
    font-family: var(--font-ui);
    font-size: 13px;
    color: var(--text);
    flex-shrink: 0;
  }

  .username {
    font-family: var(--font-ui);
    font-size: 15px;
    color: var(--text);
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .icon-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 32px;
    height: 32px;
    background: none;
    border: none;
    border-radius: 8px;
    color: var(--muted);
    flex-shrink: 0;
    transition: color 0.15s, background 0.15s;
  }
  .icon-btn:hover { color: var(--text); background: var(--surface); }

  .btn-new-room {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    padding: 9px 12px;
    font-family: var(--font-ui);
    font-size: 15px;
    letter-spacing: 0.01em;
    color: #fff;
    background: var(--accent);
    border: none;
    border-radius: 8px;
    transition: background 0.15s;
  }
  .btn-new-room:hover { background: var(--accent-hover); }

  .unauthed { gap: 6px; }

  .btn-ghost {
    padding: 9px 12px;
    font-family: var(--font-ui);
    font-size: 15px;
    color: var(--muted);
    border-radius: 8px;
    border: 1px solid var(--border);
    transition: color 0.15s, background 0.15s;
  }
  .btn-ghost:hover { color: var(--text); background: var(--surface); }

  .btn-register {
    padding: 9px 12px;
    font-family: var(--font-ui);
    font-size: 15px;
    color: #fff;
    background: var(--accent);
    border-radius: 8px;
    border: none;
    transition: background 0.15s;
  }
  .btn-register:hover { background: var(--accent-hover); }

  /* ── main ── */
  main { flex: 1; min-width: 0; overflow-x: hidden; }

  /* ── mobile ── */
  @media (max-width: 700px) {
    .sidebar {
      width: 100%;
      height: auto;
      flex-direction: row;
      align-items: center;
      position: sticky;
      top: 0;
      padding: 0 14px;
      border-right: none;
      border-bottom: 1px solid var(--border);
      z-index: 10;
    }

    .logo-link { margin-bottom: 0; margin-right: auto; }
    nav { flex-direction: row; flex: 0; gap: 0; }

    .nav-item { padding: 14px 10px; font-size: 0; border-radius: 0; background: none !important; }
    .nav-item.active { color: var(--primary); }

    .sidebar-foot {
      flex-direction: row;
      border-top: none;
      padding-top: 0;
      gap: 6px;
      align-items: center;
    }
    .user-row { gap: 4px; padding: 0; }
    .avatar { display: none; }
    .username { display: none; }
    .btn-new-room { padding: 7px 10px; font-size: 13px; }
    .btn-ghost, .btn-register { padding: 6px 10px; font-size: 13px; }
    .shell { flex-direction: column; }
  }
</style>
