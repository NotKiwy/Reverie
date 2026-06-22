<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { page } from '$app/stores';
  import { goto } from '$app/navigation';
  import { Users, Shield, Lock, Globe, LogOut, Trash2, Pencil, Check, X } from 'lucide-svelte';
  import VideoPlayer from '$lib/components/ui/VideoPlayer.svelte';
  import { api, type RoomDetail } from '$lib/api';
  import { _authed, _usr } from '$lib/stores/user';

  const _id = $derived($page.params.id as string);

  let _room     = $state<RoomDetail | null>(null);
  let _loading  = $state(true);
  let _error    = $state<string | null>(null);
  let _joining  = $state(false);
  let _leaving  = $state(false);
  let _editing  = $state(false);
  let _saving   = $state(false);
  let _save_err = $state<string | null>(null);
  let _deleting = $state(false);

  let _e_name   = $state('');
  let _e_desc   = $state('');
  let _e_url    = $state('');
  let _e_public = $state(true);

  const _is_host   = $derived(_room && $_usr ? _room.host_id === $_usr.id : false);
  const _is_member = $derived((_room?.members ?? []).some(m => m.user_id === $_usr?.id));

  let _ws: WebSocket | null = null;
  let _ws_ready  = $state(false);

  let _sync_seq  = 0;
  type SyncCmd = { playing: boolean; position: number; seq: number };
  let _syncCmd: SyncCmd | null = $state(null);

  let _player_ready    = $state(false);
  let _initial_pos     = $state(0);
  let _initial_playing = $state(false);

  let _pb_playing  = $state(false);
  let _pb_position = $state(0);

  function __ws_url(): string {
    const _tok = localStorage.getItem('access_token') ?? '';
    // Use the /ws proxy path so vite dev server forwards to the API
    return `${location.protocol === 'https:' ? 'wss' : 'ws'}://${location.host}/ws/rooms/${_id}?token=${encodeURIComponent(_tok)}`;
  }

  function __ws_connect() {
    if (!$_authed) return;
    _ws?.close();

    const _sock = new WebSocket(__ws_url());
    _ws = _sock;

    _sock.onopen = () => { _ws_ready = true; };

    _sock.onmessage = (e) => {
      let _d: any;
      try { _d = JSON.parse(e.data); } catch { return; }

      if (_d.type === 'sync') {
        _pb_playing  = _d.playing;
        _pb_position = _d.position;
        if (!_player_ready) {
          _initial_pos     = _d.position;
          _initial_playing = _d.playing;
          _player_ready    = true;
        }
        _syncCmd = { playing: _d.playing, position: _d.position, seq: ++_sync_seq };
      }
    };

    _sock.onclose = () => {
      _ws_ready = false;
      if (_ws === _sock) setTimeout(__ws_connect, 3000);
    };

    _sock.onerror = () => { _sock.close(); };
  }

  function __ws_send(msg: object) {
    if (_ws?.readyState === WebSocket.OPEN) _ws.send(JSON.stringify(msg));
  }

  function __on_play(pos: number) {
    if (!_is_host) return;
    _pb_playing  = true;
    _pb_position = pos;
    __ws_send({ type: 'play', pos });
  }

  function __on_pause(pos: number) {
    if (!_is_host) return;
    _pb_playing  = false;
    _pb_position = pos;
    __ws_send({ type: 'pause', pos });
  }

  async function __reload() {
    _room = await api.rooms.get(_id);
  }

  onMount(async () => {
    try {
      const [_data] = await Promise.all([
        api.rooms.get(_id),
        new Promise(r => setTimeout(r, 1000)),
      ]);
      _room = _data;
    } catch {
      _error = 'Room not found';
    } finally {
      _loading = false;
    }

    __ws_connect();
  });

  onDestroy(() => {
    const _sock = _ws;
    _ws = null;
    _sock?.close();
  });

  function __start_edit() {
    if (!_room) return;
    _e_name   = _room.name;
    _e_desc   = _room.description ?? '';
    _e_url    = _room.video_url ?? '';
    _e_public = _room.is_public;
    _save_err = null;
    _editing  = true;
  }

  async function __save(e: SubmitEvent) {
    e.preventDefault();
    if (!_e_name.trim() || _saving) return;
    _saving = true;
    _save_err = null;
    try {
      await api.rooms.update(_id, {
        name:        _e_name.trim(),
        description: _e_desc.trim() || undefined,
        video_url:   _e_url.trim()  || undefined,
        is_public:   _e_public,
      });
      await __reload();
      _editing = false;
    } catch (err) {
      _save_err = err instanceof Error ? err.message : 'Failed to save';
    } finally {
      _saving = false;
    }
  }

  async function __join() {
    if (!$_authed) { goto('/login'); return; }
    _joining = true;
    try { await api.rooms.join(_id); await __reload(); }
    catch (err) { _error = err instanceof Error ? err.message : 'Failed to join'; }
    finally { _joining = false; }
  }

  async function __leave() {
    _leaving = true;
    try { await api.rooms.leave(_id); await __reload(); }
    catch (err) { _error = err instanceof Error ? err.message : 'Failed to leave'; }
    finally { _leaving = false; }
  }

  async function __delete() {
    if (!confirm(`Delete "${_room?.name}"? This cannot be undone.`)) return;
    _deleting = true;
    try { await api.rooms.delete(_id); goto('/rooms'); }
    catch (err) { _error = err instanceof Error ? err.message : 'Failed to delete'; _deleting = false; }
  }

  function __src_label(url: string | null): string {
    if (!url) return '';
    if (/youtu/i.test(url))                       return 'YouTube';
    if (/vimeo/i.test(url))                       return 'Vimeo';
    if (/twitch/i.test(url))                      return 'Twitch';
    if (/\.(mp4|webm|ogg|m3u8)/i.test(url))      return 'Direct';
    return 'Link';
  }

  function __fmt_time(secs: number): string {
    const _h = Math.floor(secs / 3600);
    const _m = Math.floor((secs % 3600) / 60);
    const _s = Math.floor(secs % 60);
    return _h > 0
      ? `${_h}:${String(_m).padStart(2, '0')}:${String(_s).padStart(2, '0')}`
      : `${_m}:${String(_s).padStart(2, '0')}`;
  }
</script>

<div class="page">
  {#if _loading}
    <div class="skel-title"></div>
    <div class="skel-player"></div>
    <div class="skel-info"></div>

  {:else if _error || !_room}
    <div class="empty">{_error ?? 'Room not found'}</div>

  {:else}
    <div class="title-row">
      <div class="title-left">
        <h1>{_room.name}</h1>
      </div>

      {#if _is_host}
        <div class="host-actions">
          {#if !_editing}
            <button class="btn-edit" onclick={__start_edit}>
              <Pencil size={14} strokeWidth={1.7} /> Edit
            </button>
          {/if}
          <button class="btn-delete" onclick={__delete} disabled={_deleting}>
            <Trash2 size={14} strokeWidth={1.7} />
          </button>
        </div>
      {/if}
    </div>

    {#if _editing}
      <form class="edit-panel" onsubmit={__save}>
        {#if _save_err}
          <p class="save-err">{_save_err}</p>
        {/if}

        <div class="edit-fields">
          <div class="field">
            <label for="e-name">Room name</label>
            <input id="e-name" type="text" bind:value={_e_name} maxlength={80} required />
          </div>
          <div class="field">
            <label for="e-desc">Description <span class="opt">optional</span></label>
            <input id="e-desc" type="text" bind:value={_e_desc} maxlength={240} />
          </div>
          <div class="field wide">
            <label for="e-url">
              Video URL
              <span class="url-hint">YouTube · Vimeo · Twitch · .mp4 · .m3u8</span>
            </label>
            <input id="e-url" type="url" bind:value={_e_url} placeholder="https://..." />
          </div>
          <div class="field">
            <label>Visibility</label>
            <div class="vis-row">
              <button type="button" class="vis-btn" class:active={_e_public}
                onclick={() => _e_public = true}>
                <Globe size={13} strokeWidth={1.7} /> Public
              </button>
              <button type="button" class="vis-btn" class:active={!_e_public}
                onclick={() => _e_public = false}>
                <Lock size={13} strokeWidth={1.7} /> Private
              </button>
            </div>
          </div>
        </div>

        <div class="edit-actions">
          <button type="button" class="btn-cancel" onclick={() => _editing = false}>
            <X size={14} strokeWidth={2} /> Cancel
          </button>
          <button type="submit" class="btn-save" disabled={_saving || !_e_name.trim()}>
            <Check size={14} strokeWidth={2.2} />
            {_saving ? 'Saving…' : 'Save'}
          </button>
        </div>
      </form>
    {/if}

    <div class="layout">
      <div class="main-col">
        {#if _player_ready || !_room.video_url}
          <div class="player-wrap" class:has-bar={_is_host && !!_room.video_url}>
            <VideoPlayer
              url={_room.video_url}
              isHost={_is_host}
              onplay={__on_play}
              onpause={__on_pause}
              syncCmd={_syncCmd}
              initialPosition={_initial_pos}
              initialPlaying={_initial_playing}
            />
          </div>
        {:else}
          <div class="player-loading">
            <div class="player-spinner"></div>
          </div>
        {/if}

        {#if _is_host && _room.video_url}
          <div class="sync-bar">
            <span class="sync-status">
              {#if _pb_playing}
                <span class="dot playing"></span> Playing · {__fmt_time(_pb_position)}
              {:else}
                <span class="dot paused"></span> Paused · {__fmt_time(_pb_position)}
              {/if}
            </span>
            <span class="sync-hint">All viewers sync automatically</span>
          </div>
        {/if}

        <div class="info-block">
          <div class="badges">
            {#if _room.is_public}
              <span class="badge"><Globe size={11} strokeWidth={1.7} /> Public</span>
            {:else}
              <span class="badge"><Lock size={11} strokeWidth={1.7} /> Private</span>
            {/if}
            {#if _room.video_url}
              <span class="badge">{__src_label(_room.video_url)}</span>
            {/if}
            <span class="badge">{_pb_playing && _room.video_url ? '● Online' : '○ Offline'}</span>
          </div>
        </div>
      </div>

      <aside class="sidebar-col">
        {#if _error}
          <p class="err">{_error}</p>
        {/if}

        <div class="action-card">
          {#if _is_host}
            <p class="role-label"><Shield size={12} strokeWidth={1.7} /> You are the host</p>
          {:else if _is_member}
            <p class="role-label"><Users size={12} strokeWidth={1.7} /> You're watching</p>
          {/if}

          {#if !_is_host}
            {#if _is_member}
              <button class="btn-secondary" onclick={__leave} disabled={_leaving}>
                <LogOut size={14} strokeWidth={1.7} />
                {_leaving ? 'Leaving…' : 'Leave room'}
              </button>
            {:else}
              <button class="btn-primary" onclick={__join} disabled={_joining}>
                {_joining ? 'Joining…' : 'Join room'}
              </button>
            {/if}
          {/if}
        </div>

        <div class="members-card">
          <h3>Viewers</h3>
          {#if _room.members.length === 0}
            <p class="muted-text">No one here yet</p>
          {:else}
            <ul>
              {#each _room.members as m (m.user_id)}
                <li class="member" class:host={m.is_host}>
                  <div class="avatar">{m.username[0].toUpperCase()}</div>
                  <span class="mname">{m.username}</span>
                  {#if m.is_host}<Shield size={11} strokeWidth={1.7} class="shield" />{/if}
                </li>
              {/each}
            </ul>
          {/if}
        </div>
      </aside>
    </div>
  {/if}
</div>

<style>
  .page {
    max-width: 1280px;
    margin: 0 auto;
    padding: 28px 32px 80px;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .skel-title  { height: 44px;  border-radius: 10px; background: var(--surface); animation: pulse 1.4s ease-in-out infinite; }
  .skel-player { aspect-ratio: 16/9; border-radius: 12px; background: var(--surface); animation: pulse 1.4s ease-in-out infinite; }
  .skel-info   { height: 60px;  border-radius: 10px; background: var(--surface); animation: pulse 1.4s ease-in-out infinite; margin-top: 4px; }

  @keyframes pulse { 0%,100% { opacity:1; } 50% { opacity:.4; } }

  .empty {
    display: flex; align-items: center; justify-content: center;
    height: 400px; color: var(--muted); font-size: 17px; font-style: italic;
  }

  .title-row {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
  }

  .title-left { display: flex; flex-direction: column; gap: 8px; }

  h1 { font-size: 26px; font-weight: 400; line-height: 1.2; }

  .badges { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }

  .badge {
    display: inline-flex; align-items: center; gap: 4px;
    font-family: var(--font-ui); font-size: 11px; letter-spacing: 0.05em;
    padding: 3px 9px; border-radius: 20px;
    border: 1px solid var(--border); background: var(--surface); color: var(--muted);
  }

  .host-actions { display: flex; align-items: center; gap: 8px; flex-shrink: 0; }

  .btn-edit {
    display: flex; align-items: center; gap: 6px;
    padding: 8px 14px; font-family: var(--font-ui); font-size: 13px;
    background: var(--surface); border: 1px solid var(--border); border-radius: 8px;
    color: var(--muted); transition: color 0.15s, border-color 0.15s;
  }
  .btn-edit:hover { color: var(--text); border-color: var(--muted); }

  .btn-delete {
    display: flex; align-items: center; justify-content: center;
    width: 34px; height: 34px;
    background: none; border: 1px solid rgba(248,81,73,0.25); border-radius: 8px;
    color: #f85149; transition: background 0.15s, border-color 0.15s;
  }
  .btn-delete:hover { background: rgba(248,81,73,0.08); border-color: rgba(248,81,73,0.5); }
  .btn-delete:disabled { opacity: 0.4; cursor: not-allowed; }

  .edit-panel {
    background: var(--bg); border: 1px solid var(--border);
    border-radius: 12px; padding: 20px;
    box-shadow: var(--card-shadow);
    display: flex; flex-direction: column; gap: 16px;
  }

  .save-err {
    font-family: var(--font-ui); font-size: 13px; color: #f85149;
    padding: 8px 12px; background: rgba(248,81,73,0.08);
    border: 1px solid rgba(248,81,73,0.2); border-radius: 7px;
  }

  .edit-fields {
    display: grid; grid-template-columns: 1fr 1fr; gap: 12px;
  }

  .field { display: flex; flex-direction: column; gap: 5px; }
  .field.wide { grid-column: 1 / -1; }

  .field label {
    font-family: var(--font-ui); font-size: 12px;
    letter-spacing: 0.04em; color: var(--muted);
    display: flex; align-items: center; gap: 8px;
  }

  .opt { opacity: 0.6; font-size: 11px; }
  .url-hint { font-size: 11px; color: var(--muted); opacity: 0.55; }

  .field input {
    padding: 9px 12px;
    background: var(--bg); border: 1.5px solid var(--border); border-radius: 8px;
    color: var(--text); font-family: var(--font-ui); font-size: 14px;
    outline: none; transition: border-color 0.15s, box-shadow 0.15s;
  }
  .field input:focus {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px rgba(67, 97, 238, 0.12);
  }

  .vis-row { display: flex; gap: 8px; }

  .vis-btn {
    display: flex; align-items: center; gap: 5px;
    padding: 8px 14px; font-family: var(--font-ui); font-size: 13px;
    background: var(--bg); border: 1.5px solid var(--border); border-radius: 8px;
    color: var(--muted); transition: all 0.15s;
  }
  .vis-btn:hover  { color: var(--text); border-color: var(--muted); }
  .vis-btn.active { color: var(--accent); border-color: var(--accent); }

  .edit-actions { display: flex; gap: 8px; justify-content: flex-end; }

  .btn-cancel {
    display: flex; align-items: center; gap: 5px;
    padding: 8px 16px; font-family: var(--font-ui); font-size: 13px;
    background: none; border: 1px solid var(--border); border-radius: 8px;
    color: var(--muted); transition: color 0.15s, background 0.15s;
  }
  .btn-cancel:hover { color: var(--text); background: var(--surface2); }

  .btn-save {
    display: flex; align-items: center; gap: 5px;
    padding: 8px 18px; font-family: var(--font-ui); font-size: 13px;
    background: var(--accent); border: none; border-radius: 8px;
    color: #fff; transition: background 0.15s;
  }
  .btn-save:hover:not(:disabled) { background: var(--accent-hover); }
  .btn-save:disabled { opacity: 0.45; cursor: not-allowed; }

  .layout {
    display: grid;
    grid-template-columns: 1fr 300px;
    gap: 20px;
    align-items: start;
  }

  .main-col { display: flex; flex-direction: column; gap: 0; }

  .player-loading {
    width: 100%;
    aspect-ratio: 16 / 9;
    background: var(--surface);
    border-radius: 12px;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .player-spinner {
    width: 32px;
    height: 32px;
    border: 2px solid var(--border);
    border-top-color: var(--primary);
    border-radius: 50%;
    animation: _spin 0.8s linear infinite;
  }

  @keyframes _spin { to { transform: rotate(360deg); } }

  .player-wrap { line-height: 0; }
  .player-wrap.has-bar :global(.player) { border-radius: 10px 10px 0 0; }

  .sync-bar {
    display: flex; align-items: center; justify-content: space-between;
    padding: 8px 12px;
    background: var(--surface); border: 1px solid var(--border);
    border-top: none; border-radius: 0 0 10px 10px;
    font-family: var(--font-ui); font-size: 12px;
  }

  .sync-status { display: flex; align-items: center; gap: 6px; color: var(--text); }
  .sync-hint   { color: var(--muted); opacity: 0.6; }

  .dot {
    width: 7px; height: 7px; border-radius: 50%; flex-shrink: 0;
  }
  .dot.playing { background: #3fb950; box-shadow: 0 0 5px rgba(63,185,80,0.5); }
  .dot.paused  { background: var(--muted); }

  .info-block {
    padding: 14px 4px 0;
    display: flex; flex-direction: column; gap: 8px;
  }

  .info-row { display: flex; align-items: center; justify-content: space-between; }
  .meta     { display: flex; align-items: center; gap: 16px; }

  .meta-item {
    display: flex; align-items: center; gap: 5px;
    font-family: var(--font-ui); font-size: 13px; color: var(--muted);
  }



  .sidebar-col {
    display: flex; flex-direction: column; gap: 12px;
    position: sticky; top: 24px;
  }

  .err { font-family: var(--font-ui); font-size: 13px; color: #f85149; }

  .action-card {
    background: var(--bg); border: 1px solid var(--border);
    border-radius: 12px; padding: 16px;
    box-shadow: var(--card-shadow);
    display: flex; flex-direction: column; gap: 10px;
  }

  .role-label {
    display: flex; align-items: center; gap: 6px;
    font-family: var(--font-ui); font-size: 12px;
    letter-spacing: 0.04em; color: var(--muted); text-transform: uppercase;
  }

  .btn-primary, .btn-secondary {
    display: flex; align-items: center; justify-content: center; gap: 6px;
    padding: 10px 16px; font-family: var(--font-ui); font-size: 14px;
    border-radius: 8px; width: 100%; transition: background 0.15s;
  }
  .btn-primary  { background: var(--accent); border: none; color: #fff; }
  .btn-primary:hover:not(:disabled) { background: var(--accent-hover); }
  .btn-secondary { background: none; border: 1px solid var(--border); color: var(--muted); }
  .btn-secondary:hover:not(:disabled) { color: var(--text); background: var(--surface2); }
  .btn-primary:disabled, .btn-secondary:disabled { opacity: 0.45; cursor: not-allowed; }

  .members-card {
    background: var(--bg); border: 1px solid var(--border);
    border-radius: 12px; padding: 16px;
    box-shadow: var(--card-shadow);
  }

  .members-card h3 {
    font-family: var(--font-ui); font-size: 12px;
    letter-spacing: 0.06em; color: var(--muted);
    text-transform: uppercase; margin-bottom: 14px;
    display: flex; align-items: center; gap: 6px;
  }


  .muted-text {
    font-family: var(--font-ui); font-size: 13px;
    color: var(--muted); font-style: italic;
  }

  ul { list-style: none; display: flex; flex-direction: column; gap: 10px; }

  .member {
    display: flex; align-items: center; gap: 9px;
    font-family: var(--font-ui); font-size: 13px; color: var(--text);
  }

  .avatar {
    width: 28px; height: 28px; border-radius: 7px;
    background: var(--surface2); border: 1px solid var(--border);
    display: flex; align-items: center; justify-content: center;
    font-size: 12px; flex-shrink: 0;
  }

  .mname { flex: 1; }
  .member.host .avatar { border-color: var(--accent); }

  @media (max-width: 900px) {
    .layout { grid-template-columns: 1fr; }
    .sidebar-col { position: static; order: -1; }
    .edit-fields { grid-template-columns: 1fr; }
    .field.wide { grid-column: 1; }
  }

  @media (max-width: 700px) {
    .page { padding: 16px 16px 60px; }
    h1 { font-size: 22px; }
  }
</style>
