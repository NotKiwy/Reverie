<script lang="ts">
  import { onMount, onDestroy } from 'svelte';

  const FULL = `  $ reverie --browse

  ┌── live rooms ─────────────────┐
  │                               │
  │  cinema-club      12 watching │
  │  anime-saturday    7 watching │
  │  movie-night       3 watching │
  │  ghibli-evening    4 watching │
  │                               │
  └───────────────────────────────┘

  > joining cinema-club...
    syncing  01:23:47
    connected.

  now playing:
  Blade Runner 2049

  ────────────────────────────────
  quiz · round 3 of 5 · 840 pts
  rank  #3   +2 since last week`;

  let _text = $state('');
  let _done = $state(false);
  let _tid: ReturnType<typeof setTimeout>;

  onMount(() => { __run(); });
  onDestroy(() => clearTimeout(_tid));

  function __sleep(ms: number) {
    return new Promise<void>(r => { _tid = setTimeout(r, ms); });
  }

  async function __run() {
    while (true) {
      _text = '';
      _done = false;

      for (let i = 0; i < FULL.length; i++) {
        const ch = FULL[i];
        _text = FULL.slice(0, i + 1);
        if (ch === '\n') await __sleep(55);
        else if (ch === ' ') await __sleep(9);
        else await __sleep(20);
      }

      _done = true;
      await __sleep(4200);

      // fast-erase
      for (let i = FULL.length; i >= 0; i -= 4) {
        _text = FULL.slice(0, Math.max(0, i));
        await __sleep(6);
      }
      _text = '';
      await __sleep(600);
    }
  }
</script>

<div class="panel" class:done={_done}>
  <div class="term">
    <div class="term-bar">
      <span class="dot r"></span>
      <span class="dot y"></span>
      <span class="dot g"></span>
    </div>
    <pre class="body">{_text}<span class="cursor" class:blink={_done}>█</span></pre>
  </div>

  <div class="glow"></div>
</div>

<style>
  .panel {
    position: relative;
    width: 100%;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 48px 32px;
    background: var(--surface);
    overflow: hidden;
  }

  .glow {
    position: absolute;
    inset: 0;
    background:
      radial-gradient(ellipse at 30% 20%, rgba(167,139,202,0.08) 0%, transparent 60%),
      radial-gradient(ellipse at 70% 80%, rgba(100,80,160,0.06) 0%, transparent 50%);
    pointer-events: none;
  }

  .term {
    position: relative;
    z-index: 1;
    width: 100%;
    max-width: 400px;
    background: #0d0c11;
    border: 1px solid rgba(255,255,255,0.08);
    border-radius: 12px;
    overflow: hidden;
    box-shadow: 0 20px 60px rgba(0,0,0,0.5), 0 0 0 1px rgba(167,139,202,0.07);
  }

  .term-bar {
    display: flex;
    gap: 6px;
    padding: 10px 14px;
    border-bottom: 1px solid rgba(255,255,255,0.05);
    background: #0a0910;
  }

  .dot {
    width: 11px;
    height: 11px;
    border-radius: 50%;
    opacity: 0.7;
  }
  .dot.r { background: #ff5f57; }
  .dot.y { background: #febc2e; }
  .dot.g { background: #28c840; }

  .body {
    padding: 18px 20px 22px;
    font-family: 'JetBrains Mono', 'Fira Code', 'SF Mono', 'Menlo', monospace;
    font-size: 13px;
    line-height: 1.65;
    color: #c8c0d8;
    white-space: pre;
    overflow: hidden;
    min-height: 340px;
  }

  .cursor {
    display: inline;
    color: var(--primary);
    opacity: 1;
  }

  .cursor.blink {
    animation: _blink 1.1s step-end infinite;
  }

  @keyframes _blink {
    0%, 100% { opacity: 1; }
    50%       { opacity: 0; }
  }
</style>
