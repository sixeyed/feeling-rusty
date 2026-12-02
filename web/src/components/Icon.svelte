<script lang="ts" context="module">
  // Stroke icons on a 24px grid. Kept inline so nothing is fetched at runtime.
  const PATHS: Record<string, string> = {
    check: 'M5 12.5l4.5 4.5L19 7.5',
    x: 'M6 6l12 12M18 6L6 18',
    lock: 'M7 11V8a5 5 0 0110 0v3M6 11h12v9H6z',
    play: 'M7 5l12 7-12 7z',
    reset: 'M4 12a8 8 0 108-8H7M7 4L4 7l3 3',
    copy: 'M9 9h10v11H9zM5 15V4h10',
    external: 'M14 5h5v5M19 5l-8 8M11 6H5v13h13v-6',
    'chevron-right': 'M9 6l6 6-6 6',
    'chevron-down': 'M6 9l6 6 6-6',
    'arrow-left': 'M11 6l-6 6 6 6M5 12h14',
    'arrow-right': 'M13 6l6 6-6 6M19 12H5',
    sun: 'M12 4V2M12 22v-2M4 12H2M22 12h-2M6.3 6.3L4.9 4.9M19.1 19.1l-1.4-1.4M6.3 17.7l-1.4 1.4M19.1 4.9l-1.4 1.4M12 8a4 4 0 100 8 4 4 0 000-8z',
    moon: 'M20 14.5A8 8 0 019.5 4a8 8 0 1010.5 10.5z',
    spark: 'M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8zM19 16l.8 2.2L22 19l-2.2.8L19 22l-.8-2.2L16 19l2.2-.8z',
    file: 'M7 3h7l4 4v14H7zM14 3v4h4',
    clock: 'M12 7v5l3 2M12 3a9 9 0 100 18 9 9 0 000-18z',
    alert: 'M12 9v4M12 17h.01M10.3 4.2L2.8 17.5A2 2 0 004.5 20.5h15a2 2 0 001.7-3L13.7 4.2a2 2 0 00-3.4 0z',
    send: 'M5 12h13M12 5l7 7-7 7',
    plus: 'M12 5v14M5 12h14',
    bulb: 'M9 18h6M10 21h4M12 3a6 6 0 00-3.5 10.9c.6.5 1 1.2 1 2.1h5c0-.9.4-1.6 1-2.1A6 6 0 0012 3z',
    flag: 'M5 21V4M5 4h11l-2 4 2 4H5',
    minus: 'M6 12h12',
    folder: 'M3 6h6l2 2h10v11H3z',
    sidebar: 'M4 5h16v14H4zM9 5v14',
    code: 'M8 7l-5 5 5 5M16 7l5 5-5 5',
    book: 'M5 4h10a3 3 0 013 3v13H8a3 3 0 01-3-3zM5 17a3 3 0 013-3h10',
    dot: 'M12 11.5a.5.5 0 100 1 .5.5 0 000-1z',
  };
</script>

<script lang="ts">
  export let name: string;
  export let size = 16;
  export let stroke = 1.8;
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width={stroke}
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
  focusable="false"
>
  <path d={PATHS[name] ?? ''} />
</svg>

<style>
  svg {
    flex: none;
    display: block;
  }
</style>
