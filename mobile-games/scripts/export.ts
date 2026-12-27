/**
 * Writes export/, the folder the CZsoft website copies:
 *   engine.js            the engine: mount(host, game, options)
 *   games/<id>.js        one module per game, loaded when somebody taps Play
 *   shared/*.js          code that several games use
 *   player.css           the player's styles
 *   posters/{en,vi}/     the pictures
 *   manifest.json        the commit it all came from, a SHA-256 of every file, and each game's texts and measurements
 *
 * The modules are bundled but not minified, so a reviewer can read what the website runs.
 *   npm run export              from a clean commit
 *   npm run export -- --draft   to try something out; the website's check refuses the result
 */
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { cpSync, readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { build } from 'vite'
import type { GameDef } from '../src/engine/index.ts'
import { GAMES } from '../src/games/index.ts'
import type { Measured } from './measure.ts'
import { ROOT } from './site.ts'

const OUT = join(ROOT, 'export')
const git = (...args: string[]) => execFileSync('git', args, { cwd: ROOT, encoding: 'utf8' }).trim()

const dirty = git('status', '--porcelain', '--', '.')
if (dirty && !process.argv.includes('--draft')) throw new Error(`Commit first, so the manifest can name the source:\n${dirty}`)

const ids = Object.keys(GAMES)
await build({
  root: ROOT,
  configFile: false,
  logLevel: 'warn',
  build: {
    outDir: OUT,
    emptyOutDir: true,
    minify: false,
    target: 'es2022',
    lib: {
      formats: ['es'],
      entry: { engine: 'src/engine/index.ts', ...Object.fromEntries(ids.map((id) => [`games/${id}`, `src/games/${id}/game.ts`])) },
    },
    rollupOptions: { output: { entryFileNames: '[name].js', chunkFileNames: 'shared/[name].js' } },
  },
})
cpSync(join(ROOT, 'src/player.css'), join(OUT, 'player.css'))
cpSync(join(ROOT, 'posters'), join(OUT, 'posters'), { recursive: true })

const { about, games: measured } = JSON.parse(readFileSync(join(ROOT, 'measurements.json'), 'utf8')) as { about: object; games: Record<string, Measured> }
const games: Record<string, object> = {}
for (const id of ids) {
  const def = (await GAMES[id]!()).default as GameDef
  const say = (lang: 'en' | 'vi') => {
    const { title, how, options } = def.text[lang]
    return { title, how, ...(options && { options }) }
  }
  games[id] = { en: say('en'), vi: say('vi'), ...measured[id] }
}

const files = readdirSync(OUT, { recursive: true, encoding: 'utf8' }).filter((file) => /\.\w+$/.test(file)).sort()
const sums = Object.fromEntries(files.map((file) => [file, createHash('sha256').update(readFileSync(join(OUT, file))).digest('hex')]))
const commit = dirty ? 'draft' : git('rev-parse', 'HEAD')
writeFileSync(join(OUT, 'manifest.json'), `${JSON.stringify({ source: 'https://github.com/ncczoro/czsoft-demos', folder: 'mobile-games', commit, measured: about, games, files: sums }, null, 2)}\n`)
console.log(`${ids.length} games, ${files.length} files, from ${commit.slice(0, 7)}`)
