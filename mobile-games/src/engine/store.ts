/** Best scores, levels and the sound setting, kept in this browser only. Nothing is ever sent anywhere. */
const KEY = 'czsoft-games'

type All = Record<string, Record<string, unknown>>

function read(): All {
  try {
    const all: unknown = JSON.parse(localStorage.getItem(KEY) ?? '{}')
    return all && typeof all === 'object' ? (all as All) : {}
  } catch {
    // Storage blocked or damaged: play without it.
    return {}
  }
}

export function load<V>(game: string, key: string, fallback: V): V {
  const value = read()[game]?.[key]
  return typeof value === typeof fallback && value !== null ? (value as V) : fallback
}

export function save(game: string, key: string, value: unknown): void {
  const all = read()
  all[game] = { ...all[game], [key]: value }
  try {
    localStorage.setItem(KEY, JSON.stringify(all))
  } catch {
    // Storage blocked or full: the game goes on, the score is not kept.
  }
}
