type Wave = OscillatorType

/** Sound made in code: no audio files to download. Starts on the first tap, as phones require. */
export class Sfx {
  private ctx: AudioContext | null = null
  private out: GainNode | null = null
  on: boolean

  constructor(on: boolean) {
    this.on = on
  }

  /** Call from a tap or key press. */
  unlock(): void {
    try {
      if (!this.ctx) {
        this.ctx = new AudioContext()
        this.out = this.ctx.createGain()
        this.out.gain.value = 0.22
        this.out.connect(this.ctx.destination)
      }
      if (this.ctx.state !== 'running') void this.ctx.resume().catch(() => {})
    } catch {
      // No audio on this device: play on in silence.
    }
  }

  /** Seconds on the audio clock, for games that follow the music. 0 without audio. */
  get now(): number {
    return this.ctx?.currentTime ?? 0
  }

  sleep(): void {
    void this.ctx?.suspend().catch(() => {})
  }
  wake(): void {
    void this.ctx?.resume().catch(() => {})
  }
  close(): void {
    void this.ctx?.close().catch(() => {})
    this.ctx = null
  }

  /** One note. `slide` ends it on another pitch; `at` delays it on the audio clock. */
  tone(freq: number, ms: number, { type = 'triangle' as Wave, vol = 0.5, slide = 0, at = 0 } = {}): void {
    if (!this.on || !this.ctx || !this.out) return
    const t = Math.max(this.ctx.currentTime, at)
    const end = t + ms / 1000
    const osc = this.ctx.createOscillator()
    const gain = this.ctx.createGain()
    osc.type = type
    osc.frequency.setValueAtTime(freq, t)
    if (slide) osc.frequency.exponentialRampToValueAtTime(slide, end)
    gain.gain.setValueAtTime(0.0001, t)
    gain.gain.exponentialRampToValueAtTime(vol, t + 0.008)
    gain.gain.exponentialRampToValueAtTime(0.0001, end)
    osc.connect(gain).connect(this.out)
    osc.start(t)
    osc.stop(end + 0.02)
  }

  /** A hit of filtered noise. */
  noise(ms: number, vol = 0.35, freq = 900, at = 0): void {
    if (!this.on || !this.ctx || !this.out) return
    const { ctx } = this
    const t = Math.max(ctx.currentTime, at)
    const buffer = ctx.createBuffer(1, Math.ceil((ctx.sampleRate * ms) / 1000), ctx.sampleRate)
    const data = buffer.getChannelData(0)
    for (let i = 0; i < data.length; i++) data[i] = (Math.random() * 2 - 1) * (1 - i / data.length) ** 2
    const src = ctx.createBufferSource()
    const filter = ctx.createBiquadFilter()
    const gain = ctx.createGain()
    src.buffer = buffer
    filter.type = 'lowpass'
    filter.frequency.value = freq
    gain.gain.value = vol
    src.connect(filter).connect(gain).connect(this.out)
    src.start(t)
  }

  /** Android phones also buzz; iPhones ignore it. Off with the sound. */
  private buzz(ms: number): void {
    if (this.on) navigator.vibrate?.(ms)
  }

  tap(): void {
    this.tone(520, 60, { vol: 0.3 })
  }
  pick(): void {
    this.tone(420, 70, { vol: 0.35, slide: 620 })
  }
  drop(): void {
    this.tone(230, 90, { type: 'sine', vol: 0.6, slide: 130 })
    this.buzz(8)
  }
  /** Rises with n: chains sound better than single matches. */
  good(n = 0): void {
    const f = 523 * 2 ** (Math.min(n, 12) / 12)
    this.tone(f, 110, { vol: 0.45 })
    this.tone(f * 1.5, 160, { vol: 0.35, at: this.now + 0.06 })
    this.buzz(10)
  }
  bad(): void {
    this.tone(190, 160, { type: 'sawtooth', vol: 0.22, slide: 120 })
    this.buzz(24)
  }
  hit(): void {
    this.noise(140, 0.5, 700)
    this.buzz(16)
  }
  win(): void {
    ;[523, 659, 784, 1047].forEach((f, i) => this.tone(f, 180, { vol: 0.42, at: this.now + i * 0.09 }))
  }
  lose(): void {
    ;[392, 330, 262].forEach((f, i) => this.tone(f, 220, { vol: 0.38, at: this.now + i * 0.13 }))
  }
}
