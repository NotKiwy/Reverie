<script lang="ts">
  import { onMount } from 'svelte';
  import { Lock, Globe } from 'lucide-svelte';
  import { goto } from '$app/navigation';
  import { api } from '$lib/api';
  import { _authed } from '$lib/stores/user';

  let _name      = $state('');
  let _desc      = $state('');
  let _video_url = $state('');
  let _is_public = $state(true);
  let _submitting = $state(false);
  let _error      = $state<string | null>(null);

  onMount(() => {
    if (!$_authed) goto('/login');
  });

  async function __submit(e: SubmitEvent) {
    e.preventDefault();
    if (!_name.trim() || _submitting) return;
    _submitting = true;
    _error = null;
    try {
      const _r = await api.rooms.create({
        name:        _name.trim(),
        description: _desc.trim()      || undefined,
        video_url:   _video_url.trim() || undefined,
        is_public:   _is_public,
      });
      await goto(`/room/${_r.id}`);
    } catch (e) {
      _error = e instanceof Error ? e.message : 'Failed to create room';
      _submitting = false;
    }
  }
</script>

<div class="page">
  <div class="wrap">
    <h1>New room</h1>

    <form onsubmit={__submit} class="form">
      {#if _error}
        <p class="err">{_error}</p>
      {/if}

      <div class="field">
        <label for="name">Name</label>
        <input id="name" type="text" bind:value={_name}
          placeholder="Movie Night" maxlength={80} required autofocus />
      </div>

      <div class="field">
        <label for="desc">Description <span class="opt">optional</span></label>
        <input id="desc" type="text" bind:value={_desc}
          placeholder="What are you watching?" maxlength={240} />
      </div>

      <div class="field">
        <label for="url">Video URL <span class="opt">optional</span></label>
        <input id="url" type="url" bind:value={_video_url}
          placeholder="https://..." />
      </div>

      <div class="field">
        <label>Visibility</label>
        <div class="vis-row">
          <button type="button" class="vis-btn" class:active={_is_public}
            onclick={() => _is_public = true}>
            <Globe size={14} strokeWidth={1.7} />
            Public
          </button>
          <button type="button" class="vis-btn" class:active={!_is_public}
            onclick={() => _is_public = false}>
            <Lock size={14} strokeWidth={1.7} />
            Private
          </button>
        </div>
      </div>

      <div class="actions">
        <a href="/rooms" class="btn-cancel">Cancel</a>
        <button type="submit" class="btn-submit" disabled={_submitting || !_name.trim()}>
          {_submitting ? 'Creating…' : 'Create room'}
        </button>
      </div>
    </form>
  </div>
</div>

<style>
  .page {
    display: flex;
    align-items: flex-start;
    justify-content: center;
    padding: 60px 24px 80px;
    min-height: 100%;
  }

  .wrap {
    width: 100%;
    max-width: 500px;
  }

  h1 {
    font-size: 28px;
    font-weight: 400;
    margin-bottom: 28px;
  }

  .form {
    display: flex;
    flex-direction: column;
    gap: 14px;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 14px;
    padding: 28px;
    box-shadow: var(--card-shadow);
  }

  .err {
    font-family: var(--font-ui);
    font-size: 13px;
    color: #f85149;
  }

  .field { display: flex; flex-direction: column; gap: 7px; }

  .field label {
    font-family: var(--font-ui);
    font-size: 13px;
    letter-spacing: 0.02em;
    color: var(--muted);
  }

  .opt { font-size: 11px; opacity: 0.6; }

  .field input {
    padding: 10px 13px;
    background: var(--bg);
    border: 1.5px solid var(--border);
    border-radius: 8px;
    color: var(--text);
    font-family: var(--font-ui);
    font-size: 14px;
    outline: none;
    transition: border-color 0.15s, box-shadow 0.15s;
  }
  .field input:focus {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px rgba(67, 97, 238, 0.12);
  }

  .vis-row { display: flex; gap: 8px; }

  .vis-btn {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 9px 16px;
    font-family: var(--font-ui);
    font-size: 13px;
    letter-spacing: 0.02em;
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: 8px;
    color: var(--muted);
    transition: all 0.15s;
  }
  .vis-btn:hover  { color: var(--text); border-color: var(--muted); }
  .vis-btn.active { color: var(--accent); border-color: var(--accent); }

  .actions {
    display: flex;
    gap: 8px;
    justify-content: flex-end;
    padding-top: 4px;
  }

  .btn-cancel {
    padding: 9px 18px;
    font-family: var(--font-ui);
    font-size: 13px;
    background: none;
    border: 1px solid var(--border);
    border-radius: 8px;
    color: var(--muted);
    transition: color 0.15s, background 0.15s;
    display: flex;
    align-items: center;
  }
  .btn-cancel:hover { color: var(--text); background: var(--surface2); }

  .btn-submit {
    padding: 9px 22px;
    font-family: var(--font-ui);
    font-size: 13px;
    letter-spacing: 0.02em;
    background: var(--accent);
    border: none;
    border-radius: 8px;
    color: #fff;
    transition: background 0.15s;
  }
  .btn-submit:hover:not(:disabled) { background: var(--accent-hover); }
  .btn-submit:disabled { opacity: 0.45; cursor: not-allowed; }
</style>
