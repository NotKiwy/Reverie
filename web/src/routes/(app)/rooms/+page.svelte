<script lang="ts">
  import { onMount } from 'svelte';
  import { Users, Shield, Plus, Lock, Globe } from 'lucide-svelte';
  import { goto } from '$app/navigation';
  import { api, type Room } from '$lib/api';
  import { _authed, _usr } from '$lib/stores/user';

  let _rooms   = $state<Room[]>([]);
  let _loading = $state(true);
  let _error   = $state<string | null>(null);

  let _show_form = $state(false);
  let _submitting = $state(false);
  let _form_err   = $state<string | null>(null);

  let _name      = $state('');
  let _desc      = $state('');
  let _video_url = $state('');
  let _is_public = $state(true);

  onMount(async () => {
    try {
      const [_data] = await Promise.all([
        api.rooms.list({ limit: 40 }),
        new Promise(r => setTimeout(r, 1000)),
      ]);
      _rooms = _data;
    } catch (e) {
      _error = e instanceof Error ? e.message : 'Failed to load rooms';
    } finally {
      _loading = false;
    }
  });

  async function __create(e: SubmitEvent) {
    e.preventDefault();
    if (!_name.trim()) return;
    _submitting = true;
    _form_err   = null;
    try {
      const _r = await api.rooms.create({
        name:       _name.trim(),
        description: _desc.trim() || undefined,
        video_url:   _video_url.trim() || undefined,
        is_public:   _is_public,
      });
      await goto(`/room/${_r.id}`);
    } catch (e) {
      _form_err = e instanceof Error ? e.message : 'Failed to create room';
    } finally {
      _submitting = false;
    }
  }

  function __reset() {
    _show_form = false;
    _name = _desc = _video_url = '';
    _is_public = true;
    _form_err  = null;
  }

  const _GRADS = [
    'linear-gradient(160deg, #1a1d21 0%, #0d1117 100%)',
    'linear-gradient(160deg, #161b22 0%, #0a0c10 100%)',
    'linear-gradient(160deg, #191520 0%, #0d0d12 100%)',
    'linear-gradient(160deg, #151a1f 0%, #0b0f14 100%)',
  ];
  const _ACCENTS = ['#3d444d', '#30363d', '#3d3344', '#2d3748'];
  function __grad(id: string) {
    const _i = id.charCodeAt(0) % _GRADS.length;
    return { bg: _GRADS[_i], accent: _ACCENTS[_i] };
  }
</script>

<div class="page">
  <header>
    <h1>Rooms</h1>
    {#if $_authed}
      <button class="btn-create" onclick={() => _show_form = true}>
        <Plus size={14} strokeWidth={2} />
        New room
      </button>
    {/if}
  </header>

  {#if _show_form}
    <div class="form-wrap">
      <form onsubmit={__create} class="room-form">
        <h2>Create room</h2>

        {#if _form_err}
          <p class="form-error">{_form_err}</p>
        {/if}

        <div class="field">
          <label for="room-name">Name</label>
          <input id="room-name" type="text" bind:value={_name}
            placeholder="Movie Night" maxlength={80} required />
        </div>

        <div class="field">
          <label for="room-desc">Description <span class="opt">optional</span></label>
          <input id="room-desc" type="text" bind:value={_desc}
            placeholder="Twin Peaks S01E01" maxlength={240} />
        </div>

        <div class="field">
          <label for="room-url">Video URL <span class="opt">optional</span></label>
          <input id="room-url" type="url" bind:value={_video_url}
            placeholder="https://..." />
        </div>

        <div class="field-row">
          <button
            type="button"
            class="vis-btn"
            class:active={_is_public}
            onclick={() => _is_public = true}
          >
            <Globe size={14} strokeWidth={1.7} />
            Public
          </button>
          <button
            type="button"
            class="vis-btn"
            class:active={!_is_public}
            onclick={() => _is_public = false}
          >
            <Lock size={14} strokeWidth={1.7} />
            Private
          </button>
        </div>

        <div class="form-actions">
          <button type="button" class="btn-cancel" onclick={__reset}>Cancel</button>
          <button type="submit" class="btn-submit" disabled={_submitting || !_name.trim()}>
            {_submitting ? 'Creating…' : 'Create'}
          </button>
        </div>
      </form>
    </div>
  {/if}

  {#if _loading}
    <div class="grid">
      {#each { length: 6 } as _}
        <div class="skeleton-card"></div>
      {/each}
    </div>
  {:else if _error}
    <div class="empty">{_error}</div>
  {:else if _rooms.length === 0}
    <div class="empty">
      No rooms yet.
      {#if $_authed}
        <button class="link-btn" onclick={() => _show_form = true}>Create the first one</button>
      {:else}
        <a href="/login">Sign in</a> to create one.
      {/if}
    </div>
  {:else}
    <div class="grid">
      {#each _rooms as r (r.id)}
        {@const _g = __grad(r.id)}
        <a href="/room/{r.id}" class="card">
          <div class="thumb" style="background: {_g.bg}">
            <div class="thumb-glow" style="--c: {_g.accent}"></div>
            {#if !r.is_public}
              <span class="badge-lock"><Lock size={11} strokeWidth={1.8} /></span>
            {/if}
          </div>
          <div class="info">
            <h2>{r.name}</h2>
            <p class="video">{r.video_url ?? r.description ?? 'No video set'}</p>
            <div class="meta">
              <span class="meta-item"><Users size={13} strokeWidth={1.7} />{r.member_count}</span>
              <span class="meta-item"><Shield size={13} strokeWidth={1.7} />{r.host_username}</span>
            </div>
          </div>
        </a>
      {/each}
    </div>
  {/if}
</div>

<style>
  .page {
    max-width: 1100px;
    margin: 0 auto;
    padding: 40px 32px 80px;
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 28px;
  }

  header h1 { font-size: 28px; font-weight: 400; }

  .btn-create {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 8px 16px;
    font-family: var(--font-ui);
    font-size: 13px;
    letter-spacing: 0.02em;
    background: var(--surface2);
    border: 1px solid var(--border);
    border-radius: 8px;
    color: var(--text);
    transition: background 0.15s, border-color 0.15s;
  }
  .btn-create:hover { background: var(--surface); border-color: var(--muted); }

  /* ── create form ── */
  .form-wrap {
    margin-bottom: 32px;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 12px;
    padding: 28px 28px 24px;
    box-shadow: var(--card-shadow);
  }

  .room-form { display: flex; flex-direction: column; gap: 16px; }

  .room-form h2 {
    font-size: 20px;
    font-weight: 400;
    margin-bottom: 4px;
  }

  .form-error {
    font-family: var(--font-ui);
    font-size: 13px;
    color: #f85149;
  }

  .field { display: flex; flex-direction: column; gap: 6px; }

  .field label {
    font-family: var(--font-ui);
    font-size: 13px;
    letter-spacing: 0.02em;
    color: var(--muted);
  }

  .opt {
    font-size: 11px;
    opacity: 0.6;
  }

  .field input {
    padding: 9px 12px;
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

  .field-row { display: flex; gap: 8px; }

  .vis-btn {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 8px 14px;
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

  .form-actions { display: flex; gap: 8px; justify-content: flex-end; padding-top: 4px; }

  .btn-cancel {
    padding: 8px 18px;
    font-family: var(--font-ui);
    font-size: 13px;
    background: none;
    border: 1px solid var(--border);
    border-radius: 8px;
    color: var(--muted);
    transition: color 0.15s, background 0.15s;
  }
  .btn-cancel:hover { color: var(--text); background: var(--surface2); }

  .btn-submit {
    padding: 8px 22px;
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

  /* ── grid ── */
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
    gap: 16px;
  }

  .card {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 12px;
    overflow: hidden;
    display: block;
    box-shadow: var(--card-shadow);
    transition: border-color 0.18s, box-shadow 0.18s;
  }
  .card:hover {
    border-color: var(--muted);
    box-shadow: var(--card-shadow), 0 4px 16px rgba(0,0,0,0.12);
  }

  .thumb {
    position: relative;
    height: 148px;
    overflow: hidden;
  }

  .thumb-glow {
    position: absolute;
    inset: 0;
    background: radial-gradient(circle at 25% 55%, color-mix(in srgb, var(--c) 30%, transparent) 0%, transparent 60%);
  }

  .badge-lock {
    position: absolute;
    top: 10px;
    right: 12px;
    display: flex;
    align-items: center;
    padding: 4px 8px;
    border-radius: 20px;
    background: rgba(0,0,0,0.5);
    backdrop-filter: blur(6px);
    color: var(--muted);
  }

  .info { padding: 14px 16px 16px; }

  .info h2 {
    font-size: 19px;
    font-weight: 400;
    margin-bottom: 4px;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .video {
    font-size: 14px;
    color: var(--muted);
    margin-bottom: 12px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .meta { display: flex; align-items: center; gap: 14px; }

  .meta-item {
    display: flex;
    align-items: center;
    gap: 5px;
    font-family: var(--font-ui);
    font-size: 12px;
    color: var(--muted);
  }

  .skeleton-card {
    height: 230px;
    border-radius: 12px;
    background: var(--surface);
    border: 1px solid var(--border);
    animation: pulse 1.4s ease-in-out infinite;
  }

  @keyframes pulse {
    0%, 100% { opacity: 1; }
    50%       { opacity: 0.45; }
  }

  .empty {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    height: 320px;
    border: 1px dashed var(--border);
    border-radius: 16px;
    color: var(--muted);
    font-size: 17px;
    font-style: italic;
  }

  .empty a, .link-btn {
    color: var(--text);
    text-decoration: underline;
    background: none;
    border: none;
    font-size: inherit;
    font-style: inherit;
    cursor: pointer;
  }

  @media (max-width: 700px) {
    .page { padding: 20px 16px 60px; }
    .form-wrap { padding: 20px 16px; }
  }
</style>
