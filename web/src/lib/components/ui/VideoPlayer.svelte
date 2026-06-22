<script lang="ts">
  interface Props {
    url:             string | null;
    isHost?:         boolean;
    onplay?:         (pos: number) => void;
    onpause?:        (pos: number) => void;
    syncCmd?:        { playing: boolean; position: number; seq: number } | null;
    initialPosition?: number;
    initialPlaying?:  boolean;
  }

  let { url, isHost = false, onplay, onpause, syncCmd,
        initialPosition = 0, initialPlaying = true }: Props = $props();

  type Src = 'youtube' | 'vimeo' | 'twitch' | 'video' | 'none';

  function __detect(u: string | null): Src {
    if (!u?.trim()) return 'none';
    if (/youtu(\.be|be\.com)/i.test(u))           return 'youtube';
    if (/vimeo\.com\/\d/i.test(u))                return 'vimeo';
    if (/twitch\.tv\//i.test(u))                  return 'twitch';
    if (/\.(mp4|webm|ogg|m3u8)(\?|$)/i.test(u))  return 'video';
    return 'none';
  }

  function __yt_src(u: string): string {
    const _id    = u.match(/(?:v=|youtu\.be\/)([^&?/\s]+)/)?.[1] ?? '';
    const _start = Math.floor(initialPosition) > 0 ? `&start=${Math.floor(initialPosition)}` : '';
    return `https://www.youtube.com/embed/${_id}?rel=0&modestbranding=1&enablejsapi=1&autoplay=1${_start}`;
  }

  function __vimeo_src(u: string): string {
    const _id = u.match(/vimeo\.com\/(\d+)/)?.[1] ?? '';
    return `https://player.vimeo.com/video/${_id}?dnt=1&api=1&autoplay=1`;
  }

  function __twitch_src(u: string): string {
    const _ch   = u.match(/twitch\.tv\/([^/?#\s]+)/)?.[1] ?? '';
    const _host = typeof window !== 'undefined' ? window.location.hostname : 'localhost';
    return `https://player.twitch.tv/?channel=${_ch}&parent=${_host}`;
  }

  const _type = $derived(__detect(url));
  const _src  = $derived(
    !url         ? '' :
    _type === 'youtube' ? __yt_src(url)    :
    _type === 'vimeo'   ? __vimeo_src(url) :
    _type === 'twitch'  ? __twitch_src(url):
    ''
  );

  // ── suppress feedback loops when applying sync ──────────────────────────
  let _suppress_until = 0;
  function __suppressed(): boolean { return Date.now() < _suppress_until; }
  function __suppress():   void    { _suppress_until = Date.now() + 900; }

  // ── player references set by actions ────────────────────────────────────
  let _yt:    any                      = null;
  let _vimeo: HTMLIFrameElement | null = null;
  let _video: HTMLVideoElement  | null = null;

  // pending sync for when YT API hasn't loaded yet
  let _yt_pending: { playing: boolean; position: number } | null = null;

  // ── YouTube IFrame API ──────────────────────────────────────────────────

  function __load_yt(cb: () => void): void {
    if ((window as any).YT?.Player) { cb(); return; }
    const _prev = (window as any).onYouTubeIframeAPIReady;
    (window as any).onYouTubeIframeAPIReady = () => { _prev?.(); cb(); };
    if (!document.querySelector('script[src*="youtube.com/iframe_api"]')) {
      const _s = document.createElement('script');
      _s.src   = 'https://www.youtube.com/iframe_api';
      document.head.appendChild(_s);
    }
  }

  function __yt_action(node: HTMLIFrameElement) {
    __load_yt(() => {
      _yt?.destroy();
      _yt = new (window as any).YT.Player(node, {
        events: {
          onReady() {
            if (_yt_pending) {
              __suppress();
              _yt.seekTo(_yt_pending.position, true);
              _yt_pending.playing ? _yt.playVideo() : _yt.pauseVideo();
              _yt_pending = null;
            }
          },
          onStateChange(e: any) {
            if (__suppressed()) return;
            const _S   = (window as any).YT.PlayerState;
            const _pos = (_yt?.getCurrentTime?.() as number) ?? 0;
            if (e.data === _S.PLAYING) onplay?.(_pos);
            if (e.data === _S.PAUSED)  onpause?.(_pos);
          },
        },
      });
    });
    return {
      destroy() { _yt?.destroy(); _yt = null; },
    };
  }

  // ── Vimeo postMessage ───────────────────────────────────────────────────

  function __vimeo_action(node: HTMLIFrameElement) {
    _vimeo = node;

    function _send(method: string, value: unknown = undefined): void {
      node.contentWindow?.postMessage(
        JSON.stringify(value !== undefined ? { method, value } : { method }),
        'https://player.vimeo.com'
      );
    }

    function _on_msg(e: MessageEvent): void {
      if (e.origin !== 'https://player.vimeo.com') return;
      let _d: any;
      try { _d = typeof e.data === 'string' ? JSON.parse(e.data) : e.data; } catch { return; }
      if (__suppressed()) return;
      if (_d.event === 'play')  onplay?.(_d.data?.seconds ?? 0);
      if (_d.event === 'pause') onpause?.(_d.data?.seconds ?? 0);
    }

    node.addEventListener('load', () => {
      _send('addEventListener', 'play');
      _send('addEventListener', 'pause');
    });
    window.addEventListener('message', _on_msg);

    return {
      destroy() {
        window.removeEventListener('message', _on_msg);
        _vimeo = null;
      },
    };
  }

  // ── direct <video> ──────────────────────────────────────────────────────

  function __video_action(node: HTMLVideoElement) {
    _video = node;
    const _on_play  = () => { if (!__suppressed()) onplay?.(node.currentTime); };
    const _on_pause = () => { if (!__suppressed()) onpause?.(node.currentTime); };
    node.addEventListener('play',  _on_play);
    node.addEventListener('pause', _on_pause);
    return {
      destroy() {
        node.removeEventListener('play',  _on_play);
        node.removeEventListener('pause', _on_pause);
        _video = null;
      },
    };
  }

  // ── apply sync from WS ───────────────────────────────────────────────────

  $effect(() => {
    if (!syncCmd) return;
    const { playing, position } = syncCmd;
    __suppress();

    if (_yt) {
      _yt.seekTo(position, true);
      playing ? _yt.playVideo() : _yt.pauseVideo();
    } else if (_yt_pending !== undefined && _type === 'youtube') {
      _yt_pending = { playing, position };
    } else if (_vimeo?.contentWindow) {
      const _w    = _vimeo.contentWindow;
      const _send = (m: string, v: unknown = undefined) =>
        _w.postMessage(JSON.stringify(v !== undefined ? { method: m, value: v } : { method: m }), 'https://player.vimeo.com');
      _send('seekTo', position);
      playing ? _send('play') : _send('pause');
    } else if (_video) {
      _video.currentTime = position;
      playing ? _video.play() : _video.pause();
    }
  });
</script>

<div class="player">
  {#if _type === 'youtube'}
    {#key _src}
      <!-- svelte-ignore a11y_missing_attribute -->
      <iframe
        use:__yt_action
        src={_src}
        title="video"
        frameborder="0"
        allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; fullscreen"
        allowfullscreen
      ></iframe>
    {/key}

  {:else if _type === 'vimeo'}
    {#key _src}
      <!-- svelte-ignore a11y_missing_attribute -->
      <iframe
        use:__vimeo_action
        src={_src}
        title="video"
        frameborder="0"
        allow="autoplay; fullscreen; picture-in-picture"
        allowfullscreen
      ></iframe>
    {/key}

  {:else if _type === 'twitch'}
    <!-- svelte-ignore a11y_missing_attribute -->
    <iframe
      src={_src}
      title="video"
      frameborder="0"
      allow="autoplay; fullscreen"
      allowfullscreen
    ></iframe>

  {:else if _type === 'video'}
    <!-- svelte-ignore a11y_media_has_caption -->
    <video use:__video_action src={url!} controls={isHost} playsinline>
      Your browser doesn't support video playback.
    </video>

  {:else}
    <div class="empty">
      <p class="hint">No video set</p>
      <p class="sub">Paste a YouTube, Vimeo, Twitch or direct video URL</p>
    </div>
  {/if}

  {#if !isHost && _type !== 'none'}
    <div class="viewer-shield" aria-hidden="true"></div>
  {/if}
</div>

<style>
  .player {
    width: 100%;
    aspect-ratio: 16 / 9;
    background: #000;
    border-radius: 12px;
    overflow: hidden;
    position: relative;
  }

  iframe, video {
    width: 100%;
    height: 100%;
    display: block;
    border: none;
  }

  .empty {
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 12px;
  }

  .hint { font-family: var(--font-ui); font-size: 16px; color: var(--muted); }
  .sub  { font-family: var(--font-ui); font-size: 13px; color: var(--muted); opacity: 0.6; }

  .viewer-shield {
    position: absolute;
    inset: 0;
    z-index: 10;
    cursor: default;
  }
</style>
