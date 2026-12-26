import { get, writable } from 'svelte/store';
import type { Track } from '$lib/core/models';
import { settingsStore, updateSettings } from './settings';

/** The notice's send-off song: the album version, from Discovery. */
export const FAREWELL_TRACK: Track = {
  videoId: 'fa5IWHDbftI',
  title: 'One More Time',
  artists: [{ name: 'Daft Punk', browseId: 'UCRr1xG_2WIDs18a6cIiCxeA' }],
  album: { name: 'Discovery', browseId: 'MPREb_7ltM34kr0mH' },
  durationSeconds: 321,
  thumbnails: [{ url: 'https://yt3.googleusercontent.com/qrY7xjdjqL0FEneZKHk845JeeFjdWOgexUa_BhsUxskJ2iflhzpbofqGJZBcPHDGU9JjoZflE4yn3P74=w544-h544-l90-rj', width: 544, height: 544 }],
};

/**
 * The notice that this is the last Electron version of Cherry. It opens by
 * itself once, in the signed-in app, and the title bar's exclamation button
 * brings it back.
 */
export const finalNoticeOpen = writable(false);

// Once per run, whatever the saved flag says: it is written asynchronously, so
// a re-check right after closing could still read "unseen" and open it again.
let offered = false;

export function offerFinalNotice(): void {
  if (offered) return;
  offered = true;
  if (!get(settingsStore).finalNoticeSeen) finalNoticeOpen.set(true);
}

export function openFinalNotice(): void {
  finalNoticeOpen.set(true);
}

/** Closing it counts as read, so quitting with it open shows it again. */
export function closeFinalNotice(): void {
  finalNoticeOpen.set(false);
  if (!get(settingsStore).finalNoticeSeen) void updateSettings({ finalNoticeSeen: true });
}
