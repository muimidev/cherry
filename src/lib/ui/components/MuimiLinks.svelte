<script lang="ts">
  import { openExternal } from '$lib/ui/views/settings/openExternal';
  import githubMark from '$lib/assets/github.svg?raw';

  // Flat links to muimi's accounts, as icons named by their title (and
  // aria-label). The X and GitHub accounts still have their inane names.
  const LINKS = [
    { id: 'x', title: 'muimi on X', url: 'https://x.com/inanetools' },
    { id: 'website', title: 'The muimi website', url: 'https://muimi.dev' },
    { id: 'github', title: 'muimi on GitHub', url: 'https://github.com/inane-tools' },
  ] as const;
</script>

<!-- muimi on X, its website and its GitHub account: on the About page's
     footer and the compact card in the signed-out Settings panel. -->
<div class="flex flex-wrap items-center gap-x-2 gap-y-1">
  {#each LINKS as link (link.id)}
    <button
      data-link={link.id}
      class="flex h-7 w-7 items-center justify-center text-zinc-400 transition-colors hover:text-white"
      title={link.title}
      aria-label={link.title}
      onclick={() => openExternal(link.url)}
    >
      {#if link.id === 'x'}
        <svg viewBox="0 0 24 24" class="block h-3.5 w-3.5" fill="currentColor" aria-hidden="true">
          <path
            d="M14.234 10.162 22.977 0h-2.072l-7.591 8.824L7.251 0H.258l9.168 13.343L.258 24H2.33l8.016-9.318L16.749 24h6.993zm-2.837 3.299-.929-1.329L3.076 1.56h3.182l5.965 8.532.929 1.329 7.754 11.09h-3.182z"
          />
        </svg>
      {:else if link.id === 'website'}
        <i class="ph ph-globe text-[16px] leading-none" aria-hidden="true"></i>
      {:else}
        <span class="flex h-4 w-4 items-center justify-center [&>svg]:block [&>svg]:h-full [&>svg]:w-full" aria-hidden="true">{@html githubMark}</span>
      {/if}
    </button>
  {/each}
</div>
