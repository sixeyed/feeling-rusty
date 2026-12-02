<script lang="ts">
  import { renderMarkdown } from '../lib/markdown';

  export let source: string;
  $: html = renderMarkdown(source);
</script>

<!-- renderMarkdown sanitises with DOMPurify -->
<div class="md">{@html html}</div>
