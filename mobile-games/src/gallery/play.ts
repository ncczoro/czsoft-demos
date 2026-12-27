/** Opens one game full screen: play.html?g=block-garden&lang=vi. `seed`, `level` and `option` are for testing. */
import { mount, type Lang, type Mounted } from '../engine/index.ts'
import { GAMES } from '../games/index.ts'
import '../player.css'

declare global {
  interface Window {
    /** Read by scripts/smoke.ts and scripts/posters.ts. */
    mounted?: Mounted
  }
}

const query = new URLSearchParams(location.search)
const load = GAMES[query.get('g') ?? '']
const lang: Lang = query.get('lang') === 'vi' ? 'vi' : 'en'
document.documentElement.lang = lang

if (load) {
  const { default: def } = await load()
  document.title = def.text[lang].title
  const seed = query.get('seed')
  window.mounted = mount(document.querySelector<HTMLElement>('#game')!, def, {
    lang,
    seed: seed === null ? undefined : Number(seed),
    onClose: () => location.assign(`./?lang=${lang}`),
  })
  if (query.has('start')) window.mounted.start(Number(query.get('level') ?? 1), Number(query.get('option') ?? 0))
} else location.replace('./')
