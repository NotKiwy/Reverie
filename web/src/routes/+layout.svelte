<script lang="ts">
  import '../app.css';
  import { onMount } from 'svelte';
  import { __init_auth } from '$lib/stores/user';
  import { __init_theme } from '$lib/stores/theme';

  let { children } = $props();

  onMount(() => {
    __init_auth();
    __init_theme();
  });
</script>

{@render children()}
