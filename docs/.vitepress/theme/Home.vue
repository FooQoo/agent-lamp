<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useData, withBase } from 'vitepress'
import { line } from './line'
import enWorking from '../../images/en/working.png'
import enMixed from '../../images/en/mixed.png'
import jaWorking from '../../images/ja/working.png'
import jaMixed from '../../images/ja/mixed.png'

const { lang, frontmatter } = useData()
const words = computed(() => frontmatter.value.home)
const space = computed(() => (lang.value === 'ja' ? '' : ' '))
const board = computed(() => (lang.value === 'ja'
  ? { dark: jaWorking, bright: jaMixed }
  : { dark: enWorking, bright: enMixed }))

const root = ref<HTMLElement>()
const lit = ref<SVGPathElement>()
const glow = ref<SVGPathElement>()
const spark = ref<SVGCircleElement>()
const path = ref('')
const size = ref({ width: 0, height: 0 })
/** How many places the light has reached: the board, then the three points. */
const reached = ref(0)
const arrived = ref(false)

const tool = ref(0)
const commands = computed<string[]>(() => words.value.install.tools[tool.value].commands)
const copied = ref(false)
let forget = 0
async function copy() {
  try {
    await navigator.clipboard.writeText(commands.value.join('\n') + '\n')
  } catch {
    return // The commands can still be selected.
  }
  copied.value = true
  clearTimeout(forget)
  forget = window.setTimeout(() => { copied.value = false }, 2000)
}
function choose(i: number) {
  tool.value = i
  copied.value = false
}

const speed = { slowest: 500, fastest: 2600 }
let total = 0
let light = 0
let places: number[] = []
let depths: { length: number; y: number }[] = []
let frame = 0
let before = 0
let still = false
let watcher: ResizeObserver | undefined

const all = (selector: string) => [...root.value!.querySelectorAll<HTMLElement>(selector)]

function measure() {
  if (!root.value || !words.value) return
  const origin = root.value.getBoundingClientRect()
  const box = (el: Element) => {
    const r = el.getBoundingClientRect()
    return { left: r.left - origin.left, right: r.right - origin.left, top: r.top - origin.top, bottom: r.bottom - origin.top }
  }
  const logo = document.querySelector('.VPNavBarTitle .logo')?.getBoundingClientRect()
  const firefly = box(all('.firefly')[0])
  const scale = (firefly.right - firefly.left) / 850
  const share = total ? light / total : 0

  size.value = { width: origin.width, height: origin.height }
  const drawn = line({
    width: origin.width,
    startX: logo ? logo.left - origin.left + logo.width * 0.34 : 40,
    board: box(all('.tablet')[0]),
    pictures: all('.picture').map(box).map((b) => ({ x: (b.left + b.right) / 2, y: (b.top + b.bottom) / 2 })),
    textBottoms: all('.point').map((el) => box(el).bottom),
    tail: { x: firefly.left + 716 * scale, y: firefly.top + 12 * scale },
  })
  path.value = drawn.path

  const ruler = document.createElementNS('http://www.w3.org/2000/svg', 'path')
  places = drawn.reaches.map((part) => (ruler.setAttribute('d', part), ruler.getTotalLength()))
  ruler.setAttribute('d', drawn.path)
  total = ruler.getTotalLength()
  depths = []
  for (let length = 0, y = 0; length < total; length += 8) depths.push({ length, y: (y = Math.max(y, ruler.getPointAtLength(length).y)) })
  light = still ? total : share * total
  nextTick(() => { show(); wake() })
}

/** The light may go three quarters down the window, and to its end at the end of the page. */
function goal() {
  const page = document.documentElement
  if (still || window.scrollY + window.innerHeight >= page.scrollHeight - 4) return total
  const y = window.innerHeight * 0.76 - root.value!.getBoundingClientRect().top
  const seen = depths.find((d) => d.y > y)?.length ?? total
  // As soon as the board is in sight it lights up, however low the window is.
  const board = all('.tablet')[0].getBoundingClientRect()
  return board.top < window.innerHeight * 0.85 ? Math.max(seen, places[0]) : seen
}

function show() {
  if (!lit.value || !total) return
  for (const stroke of [lit, glow]) stroke.value!.style.strokeDasharray = `${light} ${total + 10}`
  const { x, y } = lit.value.getPointAtLength(light)
  spark.value!.style.transform = `translate(${x}px, ${y}px)`
  reached.value = places.filter((length) => light >= length - 1).length
  arrived.value = light >= total - 1
}

function wake() {
  if (frame || !total) return
  before = performance.now()
  frame = requestAnimationFrame(step)
}

function step(now: number) {
  frame = 0
  const left = goal() - light
  // What has been lit stays lit, so scrolling back changes nothing.
  if (left <= 0) return
  const pace = Math.min(speed.fastest, Math.max(speed.slowest, left * 3))
  light += Math.min(left, (pace * Math.min(50, now - before)) / 1000)
  before = now
  show()
  frame = requestAnimationFrame(step)
}

onMounted(() => {
  still = window.matchMedia('(prefers-reduced-motion: reduce)').matches
  watcher = new ResizeObserver(measure)
  watcher.observe(root.value!)
  window.addEventListener('scroll', wake, { passive: true })
})
onBeforeUnmount(() => {
  watcher?.disconnect()
  cancelAnimationFrame(frame)
  window.removeEventListener('scroll', wake)
})
watch(lang, () => nextTick(measure))
</script>

<template>
  <div v-if="words" ref="root" class="lamp">
    <svg class="line" :viewBox="`0 0 ${size.width} ${size.height}`" :width="size.width" :height="size.height" aria-hidden="true">
      <path class="unlit" :d="path" />
      <g :style="{ opacity: path ? 1 : 0 }">
        <path ref="glow" class="glow" :d="path" />
        <path ref="lit" class="lit" :d="path" />
        <circle v-show="!arrived" ref="spark" class="spark" r="3.5" />
      </g>
    </svg>

    <header class="hero">
      <h1><template v-for="part in words.headline.text" :key="part"><span>{{ part }}</span>{{ space }}</template><em>{{ words.headline.glow }}</em></h1>
      <p>{{ words.tagline }}</p>
      <div class="install">
        <div class="tools">
          <button v-for="(one, i) in words.install.tools" :key="one.name" type="button" :aria-pressed="tool === i" @click="choose(i)">{{ one.name }}</button>
        </div>
        <div class="commands">
          <code><span v-for="command in commands" :key="command">{{ command }}</span></code>
          <button type="button" :aria-label="words.install.copy" @click="copy">
            <svg viewBox="0 0 24 24" width="17" height="17" aria-hidden="true">
              <path v-if="copied" d="M5 12.5 10 17.5 19 7.5" />
              <path v-else d="M9 9h11v11H9zM5 15H4V4h11v1" />
            </svg>
            <span class="done" aria-live="polite">{{ copied ? words.install.copied : '' }}</span>
          </button>
        </div>
      </div>
      <div class="actions">
        <a class="start" :href="withBase(words.start.link)">{{ words.start.text }}</a>
        <a class="start second" href="https://github.com/FooQoo/agent-lamp">GitHub</a>
      </div>
      <p class="meta">{{ words.meta }}</p>
    </header>

    <div class="tablet" :class="{ on: reached > 0 }">
      <div class="screen">
        <img class="dark" :src="board.dark" alt="" width="2388" height="1668" />
        <img class="bright" :src="board.bright" :alt="words.board" width="2388" height="1668" />
      </div>
    </div>

    <ul class="points">
      <li v-for="(point, i) in words.points" :key="i" class="point" :class="{ on: reached > i + 1 }">
        <div class="picture" />
        <h2>{{ point.title }}</h2>
        <p>{{ point.details }}</p>
      </li>
    </ul>

    <section class="closing" :class="{ on: arrived }">
      <div>
        <h2><template v-for="part in words.closing.text" :key="part"><span>{{ part }}</span>{{ space }}</template><em>{{ words.closing.glow }}</em></h2>
        <a class="start" :href="withBase(words.start.link)">{{ words.start.text }}</a>
      </div>
      <svg class="firefly" viewBox="90 90 850 860" aria-hidden="true">
        <g v-for="kind in ['unlit', 'lit']" :key="kind" :class="kind">
          <path class="wings" pathLength="1" d="M806 132C846 282 672 284 622 400C520 224 196 112 158 246C128 366 420 424 622 400C760 356 916 480 900 614C880 748 676 672 622 400" />
          <path class="body" pathLength="1" d="M622 400C640 640 540 906 346 906C206 906 128 802 142 694C168 540 400 470 622 400" />
          <path class="drop" d="M530 532C506 672 446 798 346 798C274 798 236 744 246 686C264 610 390 566 530 532Z" />
        </g>
      </svg>
    </section>
  </div>
</template>
