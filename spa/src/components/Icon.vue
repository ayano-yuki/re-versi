<script setup lang="ts">
withDefaults(defineProps<{ name: string; size?: number }>(), { size: 18 })
const paths: Record<string, string> = {
  grid: 'M3 3h7v7H3z M14 3h7v7h-7z M3 14h7v7H3z M14 14h7v7h-7z',
  code: 'm8 5-6 7 6 7 M16 5l6 7-6 7 M14 3l-4 18',
  arrow: 'M4 12h16 M14 6l6 6-6 6',
  left: 'm15 5-7 7 7 7',
  right: 'm9 5 7 7-7 7',
  play: 'm8 4 12 8-12 8z',
  pause: 'M8 4v16 M16 4v16',
  first: 'M5 5v14 M19 5l-9 7 9 7z',
  last: 'M19 5v14 M5 5l9 7-9 7z',
  download: 'M12 3v12 m-5-5 5 5 5-5 M4 16v5h16v-5',
  reset: 'M3 10a9 9 0 1 1 2 9 M3 3v7h7',
  eraser: 'm14 3 7 7-11 11H5l-4-4z M8 10l7 7 M10 21h12',
  plus: 'M12 4v16 M4 12h16',
  check: 'm5 12 4 4L19 6',
  warning: 'm12 3 10 18H2z M12 9v5 M12 17v1',
  clock: 'M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0 M12 7v5l3 2',
  layers: 'm12 2 10 6-10 6L2 8z M2 12l10 6 10-6 M2 16l10 6 10-6',
  sparkle: 'm12 3 2.6 6.4L21 12l-6.4 2.6L12 21l-2.6-6.4L3 12l6.4-2.6z',
  help: 'M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0 M9 9a3 3 0 1 1 5 2c-2 1-2 2-2 3 M12 17v1',
  search: 'M19 10a7 7 0 1 1-14 0 7 7 0 0 1 14 0 m-2 5 5 6',
  square: 'M4 4h16v16H4z M12 7v10 M7 12h10',
}
</script>
<template>
  <svg
    :width="size"
    :height="size"
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-width="1.65"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
  >
    <path :d="paths[name] || paths.grid" />
  </svg>
</template>
