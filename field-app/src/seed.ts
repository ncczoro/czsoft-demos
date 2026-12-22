/** The state on first launch: a day already under way, so every status can be seen at once. */
import type { Lang } from './checklists.ts'
import { fresh, type State } from './store.ts'

export function seed(now: Date, lang: Lang = 'vi'): State {
  const at = (h: number, m: number) => new Date(now.getFullYear(), now.getMonth(), now.getDate(), h, m).toISOString()
  const state = fresh(lang)
  const vi = lang === 'vi'
  state.answers['J-1041'] = {
    extinguisher: { result: 'pass' },
    exits: { result: 'fail', note: vi ? 'Thùng hàng chắn cửa thoát hiểm phía kho; đã báo cửa hàng trưởng dọn ngay.' : 'Boxes blocking the fire exit by the store room; the store manager is clearing them now.' },
    signs: { result: 'pass' },
    panel: { result: 'pass' },
    log: { result: 'pass' },
  }
  state.finished['J-1041'] = at(8, 52)
  state.sent.push({ id: 'seed1041', jobId: 'J-1041', sentAt: at(8, 52) })
  state.answers['J-1042'] = {
    fridge: vi ? { value: '7,5', note: 'Tủ mát số 2 báo 7,5 °C; gioăng cửa hở.' } : { value: '7.5', note: 'Fridge 2 reads 7.5 °C; the door seal is loose.' },
    freezer: { value: '-19' },
    dates: { result: 'pass' },
  }
  return state
}
