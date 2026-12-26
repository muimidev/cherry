import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { flushSync, mount, unmount } from 'svelte';
import { get } from 'svelte/store';
import FinalNoticeDialog from '../../src/lib/ui/components/FinalNoticeDialog.svelte';
import { FAREWELL_TRACK, finalNoticeOpen, openFinalNotice } from '../../src/lib/app/services/finalNotice';
import { playTracks } from '../../src/lib/app/services/player';
import { openExternal } from '../../src/lib/ui/views/settings/openExternal';

vi.mock('$lib/app/services/settings', async () => ({ settingsStore: (await import('svelte/store')).writable({ finalNoticeSeen: true }), updateSettings: vi.fn() }));
vi.mock('$lib/app/services/player', () => ({ playTracks: vi.fn(async () => {}) }));
vi.mock('../../src/lib/ui/views/settings/openExternal', () => ({ openExternal: vi.fn() }));

let target: HTMLElement;
let component: ReturnType<typeof mount>;
const dialog = () => target.querySelector<HTMLElement>('[role=dialog]')!;

beforeEach(() => {
  finalNoticeOpen.set(false);
  target = document.createElement('div'); document.body.append(target);
  component = mount(FinalNoticeDialog, { target }); flushSync();
});
afterEach(() => { unmount(component); target.remove(); });

it('says this version ends and where the next one is, and closes with Got it', () => {
  expect(dialog()).toBeNull();
  openFinalNotice(); flushSync();
  expect(dialog().textContent).toMatch(/final version of Cherry built on Electron/);
  expect(dialog().textContent).toMatch(/download the new Rust version manually from the website, it’s out now \(no macOS version yet/);
  expect(dialog().textContent).toMatch(/inane \(\.tools\) will also be rebranding to muimi \(\.dev\)/);
  expect([...dialog().querySelectorAll('[data-final-notice-icons] img')].map(img => img.getAttribute('alt'))).toEqual(['Cherry', 'muimi']);
  const ok = dialog().querySelector<HTMLButtonElement>('[data-final-notice-ok]')!;
  expect(document.activeElement).toBe(ok);
  ok.click();
  expect(get(finalNoticeOpen)).toBe(false);
});

it('closes with Escape', () => {
  openFinalNotice(); flushSync();
  window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }));
  expect(get(finalNoticeOpen)).toBe(false);
});

it('links to muimi.dev without closing', () => {
  openFinalNotice(); flushSync();
  dialog().querySelector<HTMLButtonElement>('[data-final-notice-site]')!.click();
  expect(openExternal).toHaveBeenCalledWith('https://muimi.dev');
  expect(get(finalNoticeOpen)).toBe(true);
});

it('opens the new Cherry’s site without closing', () => {
  openFinalNotice(); flushSync();
  const button = dialog().querySelector<HTMLButtonElement>('[data-final-notice-download]')!;
  expect(button.textContent).toBe('Get the new Cherry');
  button.click();
  expect(openExternal).toHaveBeenCalledWith('https://cherry.muimi.dev');
  expect(get(finalNoticeOpen)).toBe(true);
});

it('plays One More Time from its row with the album art, and closes', () => {
  openFinalNotice(); flushSync();
  const song = dialog().querySelector<HTMLButtonElement>('[data-final-notice-song]')!;
  expect(song.textContent).toContain('One More Time');
  expect(song.textContent).toContain('Daft Punk');
  expect(song.querySelector('img')!.src).toMatch(/^https:\/\/yt3\.googleusercontent\.com\/.*=w128-h128/);
  expect(song.nextElementSibling?.textContent).toBe('not endorsed by dp, just wanted to have this link here');
  song.click();
  expect(playTracks).toHaveBeenCalledWith([FAREWELL_TRACK]);
  expect(get(finalNoticeOpen)).toBe(false);
});
