<script lang="ts">
  import { highlight } from '../lib/markdown';

  export let code: string;
  export let lang = 'rust';
  $: html = highlight(code, lang);
</script>

<pre class="code"><code>{@html html}</code></pre>

<style>
  .code {
    margin: 0;
    padding: 12px 14px;
    background: var(--code-bg);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    overflow: auto;
    font-size: 12.5px;
    line-height: 1.55;
    tab-size: 4;
  }
  code {
    font-size: inherit;
    white-space: pre;
  }
</style>
