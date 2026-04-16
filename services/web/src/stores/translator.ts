import { defineStore } from 'pinia'

import type { AnalyzeResult, ApiErrorPayload, FlowStatus, MediaKind } from '../types'

const MAX_UPLOAD_BYTES = 18 * 1024 * 1024
const SUPPORTED_IMAGE_TYPES = ['image/jpeg', 'image/jpg', 'image/png', 'image/webp']
const SUPPORTED_VIDEO_TYPES = ['video/mp4', 'video/webm', 'video/quicktime']

interface TranslatorState {
  status: FlowStatus
  selectedFile: File | null
  mediaUrl: string
  mediaKind: MediaKind | null
  result: AnalyzeResult | null
  errorMessage: string
  longWait: boolean
}

export const useTranslatorStore = defineStore('translator', {
  state: (): TranslatorState => ({
    status: 'idle',
    selectedFile: null,
    mediaUrl: '',
    mediaKind: null,
    result: null,
    errorMessage: '',
    longWait: false
  }),
  getters: {
    hasMedia: (state) => Boolean(state.selectedFile && state.mediaUrl),
    labels: (state) => {
      if (!state.result) return []
      const fromArray = state.result.emotionLabels?.filter(Boolean) ?? []
      if (fromArray.length > 0) return fromArray.slice(0, 3)
      return state.result.emotionLabel
        .split(/[、,，\s]+/)
        .map((item) => item.trim())
        .filter(Boolean)
        .slice(0, 3)
    },
    confidenceText: (state) => {
      if (!state.result) return '0%'
      return `${Math.round(Math.max(0, Math.min(1, state.result.confidence)) * 100)}%`
    }
  },
  actions: {
    selectFile(file: File, messages: { invalidType: string; tooLarge: string; failed: string }) {
      this.cleanupUrl()
      this.status = 'reading'
      this.result = null
      this.errorMessage = ''
      this.longWait = false

      const type = file.type.toLowerCase()
      const isImage = SUPPORTED_IMAGE_TYPES.includes(type)
      const isVideo = SUPPORTED_VIDEO_TYPES.includes(type)
      if (!isImage && !isVideo) {
        this.status = 'idle'
        this.errorMessage = messages.invalidType
        return
      }
      if (file.size > MAX_UPLOAD_BYTES) {
        this.status = 'idle'
        this.errorMessage = messages.tooLarge
        return
      }

      try {
        this.selectedFile = file
        this.mediaKind = isVideo ? 'video' : 'image'
        this.mediaUrl = URL.createObjectURL(file)
        this.status = 'preview'
      } catch {
        this.status = 'idle'
        this.errorMessage = messages.failed
      }
    },
    async analyze(messages: { network: string; failed: string }, locale: string) {
      if (!this.selectedFile || !this.mediaKind) return

      this.status = 'analyzing'
      this.result = null
      this.errorMessage = ''
      this.longWait = false
      const waitTimer = window.setTimeout(() => {
        this.longWait = true
      }, 9000)

      try {
        const body = new FormData()
        body.append('file', this.selectedFile, this.selectedFile.name)
        if (this.mediaKind === 'video') {
          const frame = await extractVideoFrame(this.mediaUrl)
          body.append('frame', frame, 'video-frame.jpg')
        }

        const response = await fetch(apiUrl('/analyze'), {
          method: 'POST',
          headers: {
            'x-locale': locale
          },
          body
        })
        const payload = (await response.json().catch(() => ({}))) as AnalyzeResult & ApiErrorPayload

        if (!response.ok) {
          this.errorMessage = payload.error || payload.message || messages.failed
          this.status = response.status === 422 ? 'unavailable' : 'error'
          return
        }

        this.result = payload
        this.status = 'result'
      } catch {
        this.errorMessage = messages.network
        this.status = 'error'
      } finally {
        window.clearTimeout(waitTimer)
      }
    },
    reset() {
      this.cleanupUrl()
      this.status = 'idle'
      this.selectedFile = null
      this.mediaKind = null
      this.result = null
      this.errorMessage = ''
      this.longWait = false
    },
    cleanupUrl() {
      if (this.mediaUrl) {
        URL.revokeObjectURL(this.mediaUrl)
        this.mediaUrl = ''
      }
    }
  }
})

function apiUrl(path: string) {
  const base = import.meta.env.VITE_API_BASE || '/api'
  return `${String(base).replace(/\/$/, '')}${path}`
}

async function extractVideoFrame(mediaUrl: string): Promise<Blob> {
  const video = document.createElement('video')
  video.src = mediaUrl
  video.muted = true
  video.playsInline = true
  video.preload = 'metadata'
  video.crossOrigin = 'anonymous'

  await new Promise<void>((resolve, reject) => {
    video.onloadedmetadata = () => resolve()
    video.onerror = () => reject(new Error('video metadata failed'))
  })

  video.currentTime = Math.min(0.2, Math.max(0, video.duration / 4 || 0))
  await new Promise<void>((resolve, reject) => {
    video.onseeked = () => resolve()
    video.onerror = () => reject(new Error('video seek failed'))
  })

  const canvas = document.createElement('canvas')
  const width = video.videoWidth || 720
  const height = video.videoHeight || 720
  const scale = Math.min(1, 1280 / Math.max(width, height))
  canvas.width = Math.max(1, Math.round(width * scale))
  canvas.height = Math.max(1, Math.round(height * scale))
  const context = canvas.getContext('2d')
  if (!context) throw new Error('canvas unavailable')
  context.drawImage(video, 0, 0, canvas.width, canvas.height)

  return new Promise<Blob>((resolve, reject) => {
    canvas.toBlob(
      (blob) => {
        if (blob) resolve(blob)
        else reject(new Error('frame failed'))
      },
      'image/jpeg',
      0.86
    )
  })
}
