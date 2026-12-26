import { beforeEach, expect, it, vi } from 'vitest';
import { get, type Writable } from 'svelte/store';

vi.mock('./settings', async () => {
  const { writable } = await import('svelte/store');
  const settingsStore = writable<Record<string, unknown>>({});
  // As the real store: the patch only lands once the save has finished.
  return { settingsStore, updateSettings: vi.fn(async (patch: object) => { await Promise.resolve(); settingsStore.update(s => ({ ...s, ...patch })); }) };
});

// A fresh module per test: the notice is offered once per run.
beforeEach(() => vi.resetModules());

async function start(finalNoticeSeen: boolean) {
  const settings = await import('./settings');
  (settings.settingsStore as unknown as Writable<object>).set({ finalNoticeSeen });
  return { settings, notice: await import('./finalNotice') };
}

it('opens by itself until closed, and not again before the save lands', async () => {
  const { settings, notice } = await start(false);
  notice.offerFinalNotice();
  expect(get(notice.finalNoticeOpen)).toBe(true);
  expect(settings.updateSettings).not.toHaveBeenCalled(); // showing it is not reading it
  notice.closeFinalNotice();
  notice.offerFinalNotice();
  expect(get(notice.finalNoticeOpen)).toBe(false);
  await vi.waitFor(() => expect(get(settings.settingsStore).finalNoticeSeen).toBe(true));
});

it('stays closed at startup once read, but can be reopened', async () => {
  const { settings, notice } = await start(true);
  notice.offerFinalNotice();
  expect(get(notice.finalNoticeOpen)).toBe(false);
  notice.openFinalNotice();
  expect(get(notice.finalNoticeOpen)).toBe(true);
  notice.closeFinalNotice();
  expect(get(notice.finalNoticeOpen)).toBe(false);
  expect(settings.updateSettings).not.toHaveBeenCalled();
});
