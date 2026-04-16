<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'

import { useTranslatorStore } from '../stores/translator'
import type { SupportedLocale } from '../i18n'

const GITHUB_URL = 'https://github.com/igniscloud/pet-emotion-translator'

const { t, locale } = useI18n()
const store = useTranslatorStore()

const fileInput = ref<HTMLInputElement | null>(null)
const isDragging = ref(false)
const mediaError = ref(false)
const showShareDialog = ref(false)
const copyFailed = ref(false)
const copied = ref(false)
const toast = ref('')

const uploadMessages = computed(() => ({
  invalidType: t('upload.invalidType'),
  tooLarge: t('upload.tooLarge'),
  failed: t('upload.failed')
}))

const analyzeMessages = computed(() => ({
  network: t('error.network'),
  failed: t('error.desc')
}))

const unavailableTitle = computed(() => {
  const message = store.errorMessage
  const lower = message.toLowerCase()
  if (
    message.includes('模糊') ||
    message.includes('过暗') ||
    message.includes('清楚') ||
    lower.includes('blurry') ||
    lower.includes('dark') ||
    lower.includes('clearer')
  ) {
    return t('unavailable.qualityTitle')
  }
  if (
    message.includes('没有') ||
    message.includes('识别') ||
    lower.includes('no clear') ||
    lower.includes('cat or dog') ||
    lower.includes('not identify')
  ) {
    return t('unavailable.title')
  }
  return t('unavailable.unknownTitle')
})

const unavailableDescription = computed(() => {
  if (store.errorMessage) return store.errorMessage
  return t('unavailable.unknownDesc')
})

const shareText = computed(() => {
  if (!store.result) return ''
  const isZh = locale.value === 'zh-CN'
  const labels = store.labels.join(isZh ? '、' : ', ')
  const suffix = labels ? `\n${isZh ? '情绪标签' : 'Emotion labels'}: ${labels}` : ''
  return `${isZh ? '宠物内心OS' : 'Pet inner voice'}: ${store.result.innerVoice}${suffix}\n${store.result.disclaimer}`
})

watch(
  () => locale.value,
  (value) => {
    document.documentElement.lang = value
    window.localStorage.setItem('pet-emotion-locale', value)
  },
  { immediate: true }
)

function toggleLanguage() {
  locale.value = (locale.value === 'zh-CN' ? 'en-US' : 'zh-CN') as SupportedLocale
}

function openFilePicker() {
  fileInput.value?.click()
}

function onFileInput(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  if (file) {
    handleFile(file)
    input.value = ''
  }
}

function onDrop(event: DragEvent) {
  isDragging.value = false
  const file = event.dataTransfer?.files?.[0]
  if (file) handleFile(file)
}

function handleFile(file: File) {
  mediaError.value = false
  store.selectFile(file, uploadMessages.value)
}

async function startAnalyze() {
  mediaError.value = false
  await store.analyze(analyzeMessages.value, locale.value)
}

function resetAndChoose() {
  store.reset()
  nextTick(() => openFilePicker())
}

function resetOnly() {
  store.reset()
  closeShareDialog()
}

async function shareResult() {
  if (!store.result) return
  copyFailed.value = false
  const nav = navigator as Navigator & {
    share?: (data: ShareData) => Promise<void>
    canShare?: (data: ShareData) => boolean
  }
  const data: ShareData = {
    title: t('app.brand'),
    text: shareText.value
  }
  try {
    if (nav.share && (!nav.canShare || nav.canShare(data))) {
      await nav.share(data)
      showToast(t('share.opened'))
      return
    }
    showShareDialog.value = true
  } catch {
    showToast(t('share.fallback'))
    showShareDialog.value = true
  }
}

async function copyShareText() {
  copyFailed.value = false
  try {
    await navigator.clipboard.writeText(shareText.value)
    copied.value = true
    showToast(t('share.copied'))
    window.setTimeout(() => {
      copied.value = false
    }, 1600)
  } catch {
    copyFailed.value = true
  }
}

function closeShareDialog() {
  showShareDialog.value = false
  copyFailed.value = false
  copied.value = false
}

function showToast(message: string) {
  toast.value = message
  window.setTimeout(() => {
    toast.value = ''
  }, 2200)
}
</script>

<template>
  <main class="min-h-screen bg-[#FFF8F3] text-[#24211F]">
    <header class="mx-auto flex h-16 w-full max-w-[1120px] items-center px-4 sm:px-6 lg:px-8">
      <div class="flex items-center gap-2 text-lg font-bold">
        <span class="brand-mark" aria-hidden="true">
          <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none">
            <path d="M8 11.2c1.2 0 2.1-1.4 2.1-3.1S9.2 5 8 5 5.9 6.4 5.9 8.1 6.8 11.2 8 11.2Z" fill="currentColor" />
            <path d="M16 11.2c1.2 0 2.1-1.4 2.1-3.1S17.2 5 16 5s-2.1 1.4-2.1 3.1.9 3.1 2.1 3.1Z" fill="currentColor" />
            <path d="M5.1 15.8c0-3 3.4-5.3 6.9-5.3s6.9 2.3 6.9 5.3c0 2.2-1.8 3.2-3.7 2.4-1.2-.5-2-.8-3.2-.8s-2 .3-3.2.8c-1.9.8-3.7-.2-3.7-2.4Z" fill="currentColor" />
          </svg>
        </span>
        {{ t('app.brand') }}
      </div>
      <div class="ml-auto flex items-center gap-2">
        <button class="header-action" type="button" @click="toggleLanguage">
          {{ t('app.language') }}
        </button>
        <a class="header-action" :href="GITHUB_URL" target="_blank" rel="noreferrer">
          <svg viewBox="0 0 24 24" class="h-4 w-4" fill="currentColor" aria-hidden="true">
            <path d="M12 .5A11.5 11.5 0 0 0 8.4 22.9c.58.1.8-.25.8-.56v-2.1c-3.25.7-3.94-1.38-3.94-1.38-.53-1.35-1.3-1.7-1.3-1.7-1.06-.73.08-.72.08-.72 1.18.08 1.8 1.22 1.8 1.22 1.04 1.78 2.73 1.27 3.4.97.1-.76.4-1.27.74-1.56-2.6-.3-5.33-1.3-5.33-5.78 0-1.28.46-2.33 1.2-3.15-.12-.3-.52-1.5.12-3.1 0 0 .98-.32 3.2 1.2a11.05 11.05 0 0 1 5.84 0c2.22-1.52 3.2-1.2 3.2-1.2.64 1.6.24 2.8.12 3.1.75.82 1.2 1.87 1.2 3.15 0 4.5-2.74 5.48-5.35 5.77.42.36.8 1.08.8 2.18v3.1c0 .31.21.67.81.56A11.5 11.5 0 0 0 12 .5Z" />
          </svg>
          <span>{{ t('app.github') }}</span>
        </a>
      </div>
    </header>

    <input
      ref="fileInput"
      class="sr-only"
      type="file"
      accept="image/jpeg,image/png,image/webp,video/mp4,video/webm,video/quicktime"
      @change="onFileInput"
    />

    <section v-if="store.status === 'idle' || store.status === 'reading'" class="mx-auto grid w-full max-w-[1120px] gap-8 px-4 pb-12 pt-4 sm:px-6 lg:grid-cols-[1.35fr_1fr] lg:px-8 lg:pt-10">
      <div>
        <h1 class="max-w-2xl text-[2rem] font-bold leading-tight sm:text-[2.35rem]">
          {{ t('app.title') }}
        </h1>
        <p class="mt-3 text-base leading-7 text-[#6F6660]">{{ t('app.subtitle') }}</p>

        <button
          type="button"
          class="upload-panel mt-6 flex min-h-[280px] w-full flex-col items-center justify-center gap-4 rounded-lg border border-dashed px-6 py-8 text-center shadow-[0_8px_24px_rgba(36,33,31,0.08)] transition sm:min-h-[360px]"
          :class="isDragging ? 'is-dragging' : ''"
          :disabled="store.status === 'reading'"
          @click="openFilePicker"
          @dragenter.prevent="isDragging = true"
          @dragover.prevent="isDragging = true"
          @dragleave.prevent="isDragging = false"
          @drop.prevent="onDrop"
        >
          <span class="upload-icon" aria-hidden="true">
            <svg viewBox="0 0 32 32" class="h-10 w-10" fill="none">
              <path d="M16 4v17" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" />
              <path d="m9.5 11 6.5-7 6.5 7" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round" />
              <path d="M6 20v3.5A4.5 4.5 0 0 0 10.5 28h11A4.5 4.5 0 0 0 26 23.5V20" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" />
            </svg>
          </span>
          <span class="text-xl font-bold">{{ isDragging ? t('upload.dragPrompt') : t('upload.prompt') }}</span>
          <span class="text-sm text-[#6F6660]">{{ store.status === 'reading' ? t('upload.reading') : t('upload.hint') }}</span>
          <span class="inline-flex min-h-11 items-center justify-center rounded-lg bg-[#FF6B4A] px-5 text-base font-bold text-white">
            {{ t('upload.choose') }}
          </span>
          <span class="text-sm text-[#9A9089]">{{ t('upload.limit') }}</span>
        </button>

        <p v-if="store.errorMessage" class="mt-4 rounded-lg bg-[#FFF0EE] px-4 py-3 text-sm font-semibold text-[#D94A3A]">
          {{ store.errorMessage }}
        </p>
      </div>

      <aside class="rounded-lg border border-[#E9DED7] bg-white p-5 shadow-[0_8px_24px_rgba(36,33,31,0.06)]">
        <div class="overflow-hidden rounded-lg bg-[#F7FBFA]">
          <img
            class="aspect-[4/3] w-full object-cover"
            src="https://images.unsplash.com/photo-1514888286974-6c03e2ca1dba?auto=format&fit=crop&w=900&q=80"
            alt="猫咪示例照片"
          />
        </div>
        <span class="mt-5 inline-flex rounded-full bg-[#E9FAF5] px-3 py-1 text-sm font-semibold text-[#1FA987]">{{ t('example.tag') }}</span>
        <p class="mt-4 text-xl font-bold leading-snug">{{ t('example.os') }}</p>
      </aside>

      <div class="grid gap-4 border-t border-[#E9DED7] pt-8 sm:grid-cols-3 lg:col-span-2">
        <div class="flow-step">
          <span>1</span>
          <div>
            <h2>{{ t('steps.upload') }}</h2>
            <p>{{ t('steps.uploadText') }}</p>
          </div>
        </div>
        <div class="flow-step">
          <span>2</span>
          <div>
            <h2>{{ t('steps.confirm') }}</h2>
            <p>{{ t('steps.confirmText') }}</p>
          </div>
        </div>
        <div class="flow-step">
          <span>3</span>
          <div>
            <h2>{{ t('steps.result') }}</h2>
            <p>{{ t('steps.resultText') }}</p>
          </div>
        </div>
      </div>
    </section>

    <section v-else-if="store.status === 'preview'" class="mx-auto w-full max-w-[1120px] px-4 pb-12 pt-4 sm:px-6 lg:px-8 lg:pt-8">
      <div class="mb-4 text-sm text-[#6F6660]">
        <span class="font-bold text-[#FF6B4A]">{{ t('preview.step') }}</span>
        <span class="ml-2">{{ t('preview.flow') }}</span>
      </div>
      <div class="grid gap-6 lg:grid-cols-[1.35fr_0.85fr]">
        <div class="rounded-lg border border-[#E9DED7] bg-white p-3">
          <div class="media-shell">
            <img
              v-if="store.mediaKind === 'image' && !mediaError"
              class="max-h-[68vh] w-full object-contain"
              :src="store.mediaUrl"
              alt="待分析宠物照片"
              @error="mediaError = true"
            />
            <video
              v-else-if="store.mediaKind === 'video' && !mediaError"
              class="max-h-[68vh] w-full rounded-lg"
              :src="store.mediaUrl"
              controls
              playsinline
              muted
              @error="mediaError = true"
            />
            <div v-else class="flex min-h-[320px] items-center justify-center text-sm font-semibold text-[#D94A3A]">
              {{ t('preview.failed') }}
            </div>
          </div>
        </div>

        <div class="self-start rounded-lg border border-[#E9DED7] bg-white p-6 lg:p-7">
          <h1 class="text-2xl font-bold">{{ t('preview.title') }}</h1>
          <p class="mt-3 leading-7 text-[#6F6660]">{{ t('preview.desc') }}</p>
          <p class="mt-4 rounded-lg bg-[#F7FBFA] px-4 py-3 text-sm text-[#6F6660]">{{ t('preview.note') }}</p>
          <div class="mt-6 grid gap-3">
            <button class="primary-button" type="button" :disabled="mediaError" @click="startAnalyze">
              <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" aria-hidden="true">
                <path d="M7 4v16l12-8L7 4Z" fill="currentColor" />
              </svg>
              {{ t('preview.start') }}
            </button>
            <button class="secondary-button" type="button" @click="resetAndChoose">
              <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" aria-hidden="true">
                <path d="M5 12a7 7 0 0 1 11.9-5H19v2h-5V4h2v1.2A9 9 0 1 0 20.5 13h-2A7 7 0 1 1 5 12Z" fill="currentColor" />
              </svg>
              {{ t('preview.reselect') }}
            </button>
          </div>
        </div>
      </div>
    </section>

    <section v-else-if="store.status === 'analyzing'" class="mx-auto flex w-full max-w-[1120px] justify-center px-4 py-10 sm:px-6 lg:px-8">
      <div class="w-full max-w-[560px] rounded-lg border border-[#E9DED7] bg-white p-8 text-center shadow-[0_8px_24px_rgba(36,33,31,0.08)]">
        <div class="mx-auto h-28 w-28 overflow-hidden rounded-lg bg-[#F7FBFA]">
          <img v-if="store.mediaKind === 'image'" class="h-full w-full object-cover" :src="store.mediaUrl" alt="正在分析的宠物照片缩略图" />
          <video v-else class="h-full w-full object-cover" :src="store.mediaUrl" muted playsinline />
        </div>
        <div class="loading-dots mx-auto mt-7" aria-hidden="true"><span></span><span></span><span></span></div>
        <h1 class="mt-5 text-2xl font-bold">{{ t('analyzing.title') }}</h1>
        <p class="mt-3 text-[#6F6660]">{{ store.longWait ? t('analyzing.slow') : t('analyzing.line1') }}</p>
        <button class="mt-6 text-sm font-bold text-[#6F6660] hover:text-[#FF6B4A]" type="button" @click="resetAndChoose">
          {{ t('analyzing.change') }}
        </button>
      </div>
    </section>

    <section v-else-if="store.status === 'result' && store.result" class="mx-auto w-full max-w-[1120px] px-4 pb-12 pt-4 sm:px-6 lg:px-8 lg:pt-8">
      <div class="mb-5">
        <span class="inline-flex rounded-full bg-[#E9FAF5] px-3 py-1 text-sm font-semibold text-[#1FA987]">{{ t('result.tag') }}</span>
        <h1 class="mt-3 text-2xl font-bold">{{ t('result.heading') }}</h1>
      </div>

      <div class="grid gap-7 lg:grid-cols-[0.9fr_1.1fr]">
        <div class="order-2 rounded-lg border border-[#E9DED7] bg-white p-3 lg:order-1">
          <div class="media-shell">
            <img
              v-if="store.mediaKind === 'image' && !mediaError"
              class="max-h-[68vh] w-full object-contain"
              :src="store.mediaUrl"
              alt="已分析宠物照片"
              @error="mediaError = true"
            />
            <video
              v-else-if="store.mediaKind === 'video' && !mediaError"
              class="max-h-[68vh] w-full rounded-lg"
              :src="store.mediaUrl"
              controls
              playsinline
              @error="mediaError = true"
            />
            <div v-else class="flex min-h-[300px] items-center justify-center text-sm text-[#6F6660]">{{ t('result.mediaUnavailable') }}</div>
          </div>
        </div>

        <div class="order-1 space-y-5 lg:order-2">
          <div class="os-card rounded-lg border border-[#E9DED7] bg-white p-6 sm:p-8">
            <p class="select-text text-[1.8rem] font-bold leading-tight sm:text-[2.5rem]">
              {{ store.result.innerVoice }}
            </p>
          </div>

          <div class="flex flex-wrap gap-2">
            <span v-for="label in store.labels" :key="label" class="rounded-full bg-[#E9FAF5] px-3 py-1 text-sm font-semibold text-[#1FA987]">
              {{ label }}
            </span>
            <span class="rounded-full bg-[#FFF4CF] px-3 py-1 text-sm font-semibold text-[#8A6400]">
              {{ t('result.confidence') }} {{ store.confidenceText }}
            </span>
          </div>

          <div class="rounded-lg bg-[#F7FBFA] p-5">
            <h2 class="text-base font-bold">{{ t('result.clues') }}</h2>
            <ul class="mt-3 grid gap-2 text-sm leading-6 text-[#6F6660]">
              <li v-for="item in store.result.observations" :key="item" class="flex gap-2">
                <span class="mt-2 h-1.5 w-1.5 shrink-0 rounded-full bg-[#33C6A6]"></span>
                <span>{{ item }}</span>
              </li>
            </ul>
          </div>

          <p class="text-sm leading-6 text-[#9A9089]">{{ store.result.disclaimer }}</p>

          <div class="grid gap-3 sm:grid-cols-2">
            <button class="primary-button" type="button" @click="shareResult">
              <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" aria-hidden="true">
                <path d="M18 16.1c-1 0-1.9.4-2.5 1.1L9 13.4a3.2 3.2 0 0 0 0-2.8l6.4-3.7A3 3 0 1 0 14.5 5L8.1 8.7a3 3 0 1 0 0 6.6l6.4 3.8A3 3 0 1 0 18 16.1Z" fill="currentColor" />
              </svg>
              {{ t('result.share') }}
            </button>
            <button class="secondary-button" type="button" @click="resetAndChoose">
              <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" aria-hidden="true">
                <path d="M12 5V2L7 7l5 5V9a5 5 0 1 1-4.6 7H5.3A7 7 0 1 0 12 5Z" fill="currentColor" />
              </svg>
              {{ t('result.retry') }}
            </button>
          </div>
        </div>
      </div>
    </section>

    <section v-else-if="store.status === 'unavailable'" class="mx-auto flex w-full max-w-[1120px] justify-center px-4 py-10 sm:px-6 lg:px-8">
      <div class="w-full max-w-[640px] rounded-lg border border-[#E9DED7] bg-white p-8 text-center">
        <div class="mx-auto flex h-12 w-12 items-center justify-center rounded-full bg-[#FFF0EE] text-[#D94A3A]" aria-hidden="true">
          <svg viewBox="0 0 24 24" class="h-6 w-6" fill="none">
            <path d="M12 8v5" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" />
            <path d="M12 17h.01" stroke="currentColor" stroke-width="3" stroke-linecap="round" />
            <path d="M10.3 4.9 3.4 17a2 2 0 0 0 1.7 3h13.8a2 2 0 0 0 1.7-3L13.7 4.9a2 2 0 0 0-3.4 0Z" stroke="currentColor" stroke-width="2" />
          </svg>
        </div>
        <h1 class="mt-5 text-2xl font-bold">{{ unavailableTitle }}</h1>
        <p class="mx-auto mt-3 max-w-md leading-7 text-[#6F6660]">{{ unavailableDescription }}</p>
        <div v-if="store.mediaUrl" class="mx-auto mt-6 h-36 w-52 overflow-hidden rounded-lg bg-[#F7FBFA] opacity-80">
          <img v-if="store.mediaKind === 'image'" class="h-full w-full object-cover" :src="store.mediaUrl" alt="不可分析媒体缩略图" />
          <video v-else class="h-full w-full object-cover" :src="store.mediaUrl" muted playsinline />
        </div>
        <div class="mx-auto mt-7 grid max-w-sm gap-3 sm:grid-cols-2">
          <button class="primary-button" type="button" @click="resetAndChoose">{{ t('unavailable.upload') }}</button>
          <button class="secondary-button" type="button" @click="resetOnly">{{ t('unavailable.home') }}</button>
        </div>
      </div>
    </section>

    <section v-else class="mx-auto flex w-full max-w-[1120px] justify-center px-4 py-10 sm:px-6 lg:px-8">
      <div class="w-full max-w-[560px] rounded-lg border border-[#E9DED7] bg-white p-8 text-center">
        <div class="mx-auto flex h-12 w-12 items-center justify-center rounded-full bg-[#FFF0EE] text-[#D94A3A]" aria-hidden="true">
          <svg viewBox="0 0 24 24" class="h-6 w-6" fill="none">
            <path d="M12 7v6" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" />
            <path d="M12 17h.01" stroke="currentColor" stroke-width="3" stroke-linecap="round" />
            <circle cx="12" cy="12" r="9" stroke="currentColor" stroke-width="2" />
          </svg>
        </div>
        <h1 class="mt-5 text-2xl font-bold">{{ t('error.title') }}</h1>
        <p class="mx-auto mt-3 max-w-md leading-7 text-[#6F6660]">{{ store.errorMessage || t('error.desc') }}</p>
        <div class="mx-auto mt-7 grid max-w-sm gap-3 sm:grid-cols-2">
          <button class="primary-button" type="button" @click="startAnalyze">{{ t('error.retry') }}</button>
          <button class="secondary-button" type="button" @click="resetAndChoose">{{ t('error.upload') }}</button>
        </div>
      </div>
    </section>

    <div v-if="showShareDialog" class="fixed inset-0 z-40 flex items-center justify-center bg-[rgba(36,33,31,0.36)] px-4" @click.self="closeShareDialog">
      <div class="w-full max-w-[460px] rounded-lg bg-white p-6 shadow-[0_18px_50px_rgba(36,33,31,0.18)]">
        <h2 class="text-xl font-bold">{{ t('share.title') }}</h2>
        <p class="mt-4 max-h-32 overflow-auto rounded-lg bg-[#F7FBFA] p-4 text-lg font-bold leading-snug">{{ store.result?.innerVoice }}</p>
        <button class="primary-button mt-5 w-full" type="button" @click="copyShareText">
          {{ copied ? t('share.copied') : t('share.copy') }}
        </button>
        <p v-if="copyFailed" class="mt-3 rounded-lg bg-[#FFF0EE] px-3 py-2 text-sm text-[#D94A3A]">{{ t('share.copyFailed') }}</p>
        <button class="secondary-button mt-3 w-full" type="button" @click="closeShareDialog">{{ t('share.close') }}</button>
      </div>
    </div>

    <div v-if="toast" class="fixed bottom-5 left-1/2 z-50 -translate-x-1/2 rounded-lg bg-[#24211F] px-4 py-3 text-sm font-bold text-white shadow-lg">
      {{ toast }}
    </div>
  </main>
</template>
