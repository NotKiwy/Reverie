<script lang="ts">
  import { onMount } from 'svelte';
  import { Users, Shield } from 'lucide-svelte';
  import { api, type Room } from '$lib/api';

  let _rooms  = $state<Room[]>([]);
  let _loading = $state(true);
  let _error   = $state<string | null>(null);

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

  function __yt_id(url: string | null): string | null {
    if (!url) return null;
    return url.match(/(?:v=|youtu\.be\/)([^&?/\s]+)/)?.[1] ?? null;
  }

  function __vimeo_id(url: string | null): string | null {
    if (!url) return null;
    return url.match(/vimeo\.com\/(\d+)/)?.[1] ?? null;
  }

  function __thumb(url: string | null): string | null {
    const _yt = __yt_id(url);
    if (_yt) return `https://img.youtube.com/vi/${_yt}/mqdefault.jpg`;
    const _vm = __vimeo_id(url);
    if (_vm) return `https://vumbnail.com/${_vm}.jpg`;
    return null;
  }
</script>

<div class="page">
  <header>
    <h1>What's on right now</h1>
  </header>

  {#if _loading}
    <div class="grid">
      {#each { length: 6 } as _}
        <div class="skeleton-card"></div>
      {/each}
    </div>
  {:else if _error}
    <div class="empty">{_error}</div>
  {:else if _rooms.length === 0}
    <div class="empty">No rooms yet — <a href="/room/new">create one</a></div>
  {:else}
    <div class="grid">
      {#each _rooms as r (r.id)}
        {@const _thumb = __thumb(r.video_url)}
        <a href="/room/{r.id}" class="card">
          <div class="thumb" class:has-thumb={!!_thumb}>
            {#if _thumb}
              <img src={_thumb} alt={r.name} class="thumb-img" />
              <div class="thumb-overlay"></div>
            {:else}
              <div class="thumb-empty">
                <span class="no-video">No video</span>
              </div>
            {/if}
            <span class="status" class:online={!!r.video_url}>{r.video_url ? '● Online' : '○ Offline'}</span>
          </div>

          <div class="info">
            <h2>{r.name}</h2>
            <p class="desc">{r.description ?? ''}</p>
            <div class="meta">
              <span class="meta-item">
                <Users size={13} strokeWidth={1.7} />
                {r.member_count}
              </span>
              <span class="meta-item">
                <Shield size={13} strokeWidth={1.7} />
                {r.host_username}
              </span>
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

  header { margin-bottom: 28px; }

  header h1 {
    font-size: 28px;
    font-weight: 400;
  }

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
    aspect-ratio: 16 / 9;
    overflow: hidden;
    background: #0d1117;
  }

  .thumb-img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .thumb-overlay {
    position: absolute;
    inset: 0;
    background: linear-gradient(to top, rgba(0,0,0,0.45) 0%, transparent 55%);
  }

  .thumb-empty {
    width: 100%;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .no-video {
    font-family: var(--font-ui);
    font-size: 12px;
    color: var(--muted);
    opacity: 0.4;
    letter-spacing: 0.08em;
  }

  .status {
    position: absolute;
    top: 10px;
    right: 12px;
    font-family: var(--font-ui);
    font-size: 11px;
    letter-spacing: 0.05em;
    padding: 3px 9px;
    border-radius: 20px;
    background: rgba(0,0,0,0.55);
    backdrop-filter: blur(6px);
    color: var(--muted);
  }
  .status.online { color: #6ee7a0; }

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

  .desc {
    font-size: 14px;
    color: var(--muted);
    margin-bottom: 12px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    min-height: 20px;
  }

  .meta {
    display: flex;
    align-items: center;
    gap: 14px;
  }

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
    height: 320px;
    border: 1px dashed var(--border);
    border-radius: 16px;
    color: var(--muted);
    font-size: 17px;
    font-style: italic;
    gap: 6px;
  }

  .empty a { color: var(--text); text-decoration: underline; }

  @media (max-width: 700px) {
    .page { padding: 20px 16px 60px; }
  }
</style>
