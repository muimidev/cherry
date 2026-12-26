<script lang="ts">
  import { fade, fly } from '$lib/ui/transitions';
  import { closeFinalNotice, FAREWELL_TRACK, finalNoticeOpen } from '$lib/app/services/finalNotice';
  import { playTracks } from '$lib/app/services/player';
  import { thumbnailSources, trackDisplayArtists } from '$lib/core/models';
  import { artwork } from '$lib/ui/actions/artwork';
  import { openExternal } from '$lib/ui/views/settings/openExternal';
  import DialogHeader from './DialogHeader.svelte';
  import { overlayScrollbar } from '$lib/ui/actions/overlayScrollbar';
  import cherryLogo from '$lib/assets/logo.png';
  import muimiLogo from '$lib/assets/muimi-mark.webp';

  const art = thumbnailSources(FAREWELL_TRACK.thumbnails, 128);
  function playFarewell(): void {
    closeFinalNotice();
    void playTracks([FAREWELL_TRACK]);
  }

  function focusFirst(node: HTMLButtonElement) {
    const previous = document.activeElement;
    node.focus();
    return { destroy() { if (previous instanceof HTMLElement && previous.isConnected) previous.focus(); } };
  }
  function onKey(event: KeyboardEvent): void {
    if ($finalNoticeOpen && event.key === 'Escape') closeFinalNotice();
  }
  /** Keep Tab inside the dialog. */
  function trapTab(event: KeyboardEvent): void {
    if (event.key !== 'Tab') return;
    const buttons = [...(event.currentTarget as HTMLElement).querySelectorAll<HTMLButtonElement>('button')];
    const [from, to] = event.shiftKey ? [buttons[0], buttons.at(-1)] : [buttons.at(-1), buttons[0]];
    if (document.activeElement === from) { event.preventDefault(); to?.focus(); }
  }
</script>

<svelte:window onkeydown={onKey} />

{#if $finalNoticeOpen}
  <!-- svelte-ignore a11y_no_static_element_interactions a11y_click_events_have_key_events -->
  <div
    class="fixed inset-0 z-[70] flex items-center justify-center bg-scrim/60 p-4 backdrop-blur-[3px]"
    role="presentation"
    onclick={closeFinalNotice}
    in:fade={{ duration: 150 }}
    out:fade={{ duration: 120 }}
  >
    <!-- svelte-ignore a11y_no_static_element_interactions a11y_click_events_have_key_events -->
    <div
      class="flex max-h-[86vh] w-full max-w-lg flex-col overflow-hidden rounded-2xl cherry-glass shadow-[0_30px_80px_rgba(0,0,0,0.72)]"
      role="dialog"
      aria-modal="true"
      aria-label="A new Cherry is here"
      tabindex="-1"
      onclick={(event) => event.stopPropagation()}
      onkeydown={trapTab}
      in:fly={{ y: -10, duration: 220 }}
    >
      <DialogHeader title="A new Cherry is here" onClose={closeFinalNotice}>
        <div class="mb-4 flex items-center gap-3" data-final-notice-icons>
          <img src={cherryLogo} alt="Cherry" class="h-14 w-14 rounded-2xl shadow-lg" />
          <img src={muimiLogo} alt="muimi" width="384" height="357" class="h-14 w-auto" />
        </div>
      </DialogHeader>
      <div use:overlayScrollbar class="cherry-overlay-scroll min-h-0 flex-1 space-y-3 px-6 text-[13px] leading-relaxed text-zinc-300">
        <p>This is the final version of Cherry built on Electron, this means that you will have to download the new Rust version manually from the website, it’s out now (no macOS version yet though).</p>
        <p>Now I know that this is kind of annoying, but, I fully believe that it will be worth it. This version of Cherry will not be receiving updates anymore, and the new version is a lot lighter (2.5 to 4.6 times less ram usage) but still the same Cherry that this older version is.</p>
        <p>inane (.tools) will also be rebranding to muimi (.dev), this is merely a formality, still the same person working on it, nothing will change (yknow, aside from the website address, social media handles, and the name that appears in the credits)</p>
        <button
          class="group flex w-full items-center gap-3 rounded-xl bg-white/[0.06] p-2 pr-4 text-left transition-colors hover:bg-white/[0.1]"
          aria-label={`Play ${FAREWELL_TRACK.title} by Daft Punk`} data-final-notice-song onclick={playFarewell}
        >
          <span class="flex h-12 w-12 shrink-0 overflow-hidden rounded-lg bg-[var(--color-art)]">
            <img use:artwork={{ urls: art }} alt="" class="h-full w-full object-cover" />
          </span>
          <span class="min-w-0 flex-1">
            <span class="block truncate text-[14px] font-semibold text-white">{FAREWELL_TRACK.title}</span>
            <span class="mt-0.5 block truncate text-[12px] text-zinc-400">{trackDisplayArtists(FAREWELL_TRACK)}</span>
          </span>
          <i class="ph-fill ph-play shrink-0 text-lg leading-none text-zinc-300 group-hover:text-white" aria-hidden="true"></i>
        </button>
        <p class="!mt-1.5 px-2 text-[10px] text-zinc-500" data-final-notice-song-note>not endorsed by dp, just wanted to have this link here</p>
      </div>
      <footer class="flex shrink-0 flex-wrap justify-end gap-2 p-6">
        <button class="cherry-settings-button" data-final-notice-site onclick={() => openExternal('https://muimi.dev')}>Visit muimi.dev</button>
        <button use:focusFirst class="cherry-settings-button" data-final-notice-ok onclick={closeFinalNotice}>Got it</button>
        <button class="cherry-settings-button" data-tone="accent" data-final-notice-download onclick={() => openExternal('https://cherry.muimi.dev')}>Get the new Cherry</button>
      </footer>
    </div>
  </div>
{/if}
