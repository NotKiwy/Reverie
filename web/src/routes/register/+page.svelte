<script lang="ts">
  import { goto } from '$app/navigation';
  import { Eye, EyeOff } from 'lucide-svelte';
  import Logo from '$lib/components/ui/Logo.svelte';
  import { api } from '$lib/api';
  import { __set_auth } from '$lib/stores/user';

  let _username = $state('');
  let _email    = $state('');
  let _pwd      = $state('');
  let _loading  = $state(false);
  let _err      = $state('');
  let _show_pwd = $state(false);

  async function __submit(e: SubmitEvent) {
    e.preventDefault();
    _loading = true;
    _err = '';
    try {
      const _res = await api.auth.register({ username: _username, email: _email, password: _pwd }) as any;
      __set_auth(_res.access_token, _res.refresh_token, _res.user);
      goto('/');
    } catch (e: any) {
      _err = e.message ?? 'Something went wrong';
    } finally {
      _loading = false;
    }
  }
</script>

<div class="page">
  <div class="wrap">
    <a href="/" class="logo-link">
      <Logo size={190} />
    </a>

    <div class="card">
      <h1>Create account</h1>

      {#if _err}
        <p class="err">{_err}</p>
      {/if}

      <form onsubmit={__submit}>
        <div class="field">
          <label for="username">Username</label>
          <input id="username" type="text" bind:value={_username}
            autocomplete="username" required placeholder=" " />
        </div>

        <div class="field">
          <label for="email">Email</label>
          <input id="email" type="email" bind:value={_email}
            autocomplete="email" required placeholder=" " />
        </div>

        <div class="field">
          <label for="pwd">Password</label>
          <div class="input-wrap">
            <input id="pwd" type={_show_pwd ? 'text' : 'password'} bind:value={_pwd}
              autocomplete="new-password" required placeholder=" " />
            <button type="button" class="eye-btn" onclick={() => _show_pwd = !_show_pwd}
              tabindex="-1" aria-label="Toggle password visibility">
              {#if _show_pwd}
                <EyeOff size={16} strokeWidth={1.7} />
              {:else}
                <Eye size={16} strokeWidth={1.7} />
              {/if}
            </button>
          </div>
        </div>

        <button type="submit" class="btn-submit" disabled={_loading}>
          {_loading ? 'Creating…' : 'Create account'}
        </button>
      </form>

      <div class="divider"><span>or</span></div>

      <div class="oauth">
        <button class="oauth-btn" onclick={() => api.oauth.google()}>
          <svg viewBox="0 0 24 24" width="17" height="17" aria-hidden="true">
            <path fill="#4285F4" d="M22.56 12.25c0-.78-.07-1.53-.2-2.25H12v4.26h5.92c-.26 1.37-1.04 2.53-2.21 3.31v2.77h3.57c2.08-1.92 3.28-4.74 3.28-8.09z"/>
            <path fill="#34A853" d="M12 23c2.97 0 5.46-.98 7.28-2.66l-3.57-2.77c-.98.66-2.23 1.06-3.71 1.06-2.86 0-5.29-1.93-6.16-4.53H2.18v2.84C3.99 20.53 7.7 23 12 23z"/>
            <path fill="#FBBC05" d="M5.84 14.09c-.22-.66-.35-1.36-.35-2.09s.13-1.43.35-2.09V7.07H2.18C1.43 8.55 1 10.22 1 12s.43 3.45 1.18 4.93l2.85-2.22.81-.62z"/>
            <path fill="#EA4335" d="M12 5.38c1.62 0 3.06.56 4.21 1.64l3.15-3.15C17.45 2.09 14.97 1 12 1 7.7 1 3.99 3.47 2.18 7.07l3.66 2.84c.87-2.6 3.3-4.53 6.16-4.53z"/>
          </svg>
          Google
        </button>
        <button class="oauth-btn" onclick={() => api.oauth.github()}>
          <svg viewBox="0 0 24 24" width="17" height="17" fill="currentColor" aria-hidden="true">
            <path d="M12 2C6.477 2 2 6.484 2 12.017c0 4.425 2.865 8.18 6.839 9.504.5.092.682-.217.682-.483 0-.237-.008-.868-.013-1.703-2.782.605-3.369-1.343-3.369-1.343-.454-1.158-1.11-1.466-1.11-1.466-.908-.62.069-.608.069-.608 1.003.07 1.531 1.032 1.531 1.032.892 1.53 2.341 1.088 2.91.832.092-.647.35-1.088.636-1.338-2.22-.253-4.555-1.113-4.555-4.951 0-1.093.39-1.988 1.029-2.688-.103-.253-.446-1.272.098-2.65 0 0 .84-.27 2.75 1.026A9.564 9.564 0 0112 6.844c.85.004 1.705.115 2.504.337 1.909-1.296 2.747-1.027 2.747-1.027.546 1.379.202 2.398.1 2.651.64.7 1.028 1.595 1.028 2.688 0 3.848-2.339 4.695-4.566 4.943.359.309.678.92.678 1.855 0 1.338-.012 2.419-.012 2.747 0 .268.18.58.688.482A10.019 10.019 0 0022 12.017C22 6.484 17.522 2 12 2z"/>
          </svg>
          GitHub
        </button>
      </div>

      <p class="switch">Already have an account? <a href="/login">Sign in</a></p>
    </div>
  </div>
</div>

<style>
  .page {
    min-height: 100dvh;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 40px 16px;
    background: var(--auth-bg);
    transition: background 0.2s;
  }

  .wrap {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 24px;
    width: 100%;
    max-width: 420px;
  }

  .logo-link { opacity: 0.88; transition: opacity 0.15s; margin-right: 18px; margin-top: 32px; }
  .logo-link:hover { opacity: 1; }

  /* ── card ── */
  .card {
    width: 100%;
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: 20px;
    padding: 28px 28px 24px;
    box-shadow: var(--card-shadow);
  }

  h1 {
    font-size: 28px;
    font-weight: 400;
    margin-bottom: 18px;
  }

  /* ── error ── */
  .err {
    font-family: var(--font-ui);
    font-size: 13px;
    color: #f85149;
    margin-bottom: 16px;
    padding: 9px 13px;
    background: rgba(248, 81, 73, 0.08);
    border: 1px solid rgba(248, 81, 73, 0.2);
    border-radius: 8px;
  }

  /* ── form ── */
  form { display: flex; flex-direction: column; gap: 12px; }

  .field { display: flex; flex-direction: column; gap: 5px; }

  .field label {
    font-family: var(--font-ui);
    font-size: 14px;
    letter-spacing: 0.03em;
    color: var(--muted);
  }

  .field input,
  .input-wrap input {
    width: 100%;
    padding: 12px 14px;
    background: var(--bg);
    border: 1.5px solid var(--border);
    border-radius: 10px;
    color: var(--text);
    font-family: var(--font-ui);
    font-size: 16px;
    outline: none;
    transition: border-color 0.15s, box-shadow 0.15s;
  }
  .field input:focus,
  .input-wrap input:focus {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px rgba(67, 97, 238, 0.12);
  }

  .input-wrap { position: relative; }
  .input-wrap input { padding-right: 42px; }

  .eye-btn {
    position: absolute;
    right: 12px;
    top: 50%;
    transform: translateY(-50%);
    background: none;
    border: none;
    color: var(--muted);
    display: flex;
    align-items: center;
    padding: 2px;
    transition: color 0.15s;
  }
  .eye-btn:hover { color: var(--text); }

  /* ── submit ── */
  .btn-submit {
    margin-top: 4px;
    padding: 13px;
    font-family: var(--font-ui);
    font-size: 15px;
    letter-spacing: 0.03em;
    color: #ffffff;
    background: var(--accent);
    border: none;
    border-radius: 10px;
    transition: background 0.15s;
  }
  .btn-submit:hover:not(:disabled) { background: var(--accent-hover); }
  .btn-submit:disabled { opacity: 0.5; cursor: default; }

  /* ── divider ── */
  .divider {
    display: flex;
    align-items: center;
    gap: 12px;
    margin: 16px 0;
    color: var(--muted);
    font-family: var(--font-ui);
    font-size: 12px;
    letter-spacing: 0.06em;
  }
  .divider::before, .divider::after {
    content: '';
    flex: 1;
    height: 1px;
    background: var(--border);
  }

  /* ── oauth ── */
  .oauth {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }

  .oauth-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    padding: 11px 12px;
    font-family: var(--font-ui);
    font-size: 14px;
    letter-spacing: 0.02em;
    color: var(--text);
    background: var(--bg);
    border: 1.5px solid var(--border);
    border-radius: 10px;
    transition: border-color 0.15s, background 0.15s;
  }
  .oauth-btn:hover { background: var(--surface); border-color: var(--muted); }

  /* ── footer ── */
  .switch {
    text-align: center;
    margin-top: 16px;
    font-family: var(--font-ui);
    font-size: 14px;
    color: var(--muted);
  }
  .switch a {
    color: var(--accent);
    font-weight: 600;
  }
  .switch a:hover { text-decoration: underline; }
</style>
