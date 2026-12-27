/** The list of games, for local use. The CZsoft site has its own pages for them. */
import { GAMES } from '../games/index.ts'

const lang = new URLSearchParams(location.search).get('lang') === 'vi' ? 'vi' : 'en'
if (lang === 'vi') {
  document.documentElement.lang = 'vi'
  document.querySelector('h1')!.textContent = 'Game di động'
  const other = document.querySelector<HTMLAnchorElement>('#other')!
  other.href = '?lang=en'
  other.textContent = 'English'
}
const list = document.querySelector('#games')!
for (const [id, load] of Object.entries(GAMES)) {
  const link = document.createElement('a')
  link.href = `play.html?g=${id}&lang=${lang}`
  link.textContent = (await load()).default.text[lang].title
  const item = document.createElement('li')
  item.append(link)
  list.append(item)
}
