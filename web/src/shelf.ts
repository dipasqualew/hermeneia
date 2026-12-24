/** What was read, and how far. It stays in this browser. */

import type { Settings } from "./api.ts";

export type Volume = {
  settings: Settings;
  title: string;
  author: string;
  /** The first paragraph in view when it was last open. */
  paragraph: number;
  /** From 0 to 1. */
  progress: number;
};

const key = "hermeneia.shelf";

/** The latest first. */
export function loadShelf(): Volume[] {
  try {
    const kept = JSON.parse(localStorage.getItem(key) ?? "[]");
    return Array.isArray(kept) ? kept.filter((volume) => volume?.settings?.entry) : [];
  } catch {
    return [];
  }
}

export const find = (entry: string) =>
  loadShelf().find(({ settings }) => settings.entry === entry);

const store = (volumes: Volume[]) => {
  try {
    localStorage.setItem(key, JSON.stringify(volumes.slice(0, 24)));
  } catch {
    // Reading goes on without a bookmark.
  }
};

export const remove = (entry: string) =>
  store(loadShelf().filter(({ settings }) => settings.entry !== entry));

export const put = (volume: Volume) =>
  store([
    volume,
    ...loadShelf().filter(({ settings }) => settings.entry !== volume.settings.entry),
  ]);
