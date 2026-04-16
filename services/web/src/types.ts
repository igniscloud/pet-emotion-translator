export type FlowStatus = 'idle' | 'reading' | 'preview' | 'analyzing' | 'result' | 'unavailable' | 'error'

export type MediaKind = 'image' | 'video'

export interface AnalyzeResult {
  petType: 'cat' | 'dog' | 'unknown'
  emotionLabel: string
  emotionLabels?: string[]
  innerVoice: string
  observations: string[]
  confidence: number
  disclaimer: string
}

export interface ApiErrorPayload {
  error?: string
  message?: string
}
