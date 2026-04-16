import { createI18n } from 'vue-i18n'

export type SupportedLocale = 'en-US' | 'zh-CN'

export const supportedLocales: SupportedLocale[] = ['en-US', 'zh-CN']

export function initialLocale(): SupportedLocale {
  const saved = window.localStorage.getItem('pet-emotion-locale')
  if (saved === 'zh-CN' || saved === 'en-US') return saved
  return 'en-US'
}

export const i18n = createI18n({
  legacy: false,
  locale: initialLocale(),
  fallbackLocale: 'en-US',
  messages: {
    'en-US': {
      app: {
        brand: 'Pet Emotion Translator',
        title: 'Upload a cat or dog expression. Translate the inner monologue.',
        subtitle: 'Photos and short videos both work. The result is for fun.',
        language: '中文',
        github: 'GitHub'
      },
      upload: {
        prompt: 'Drop your cat or dog here',
        dragPrompt: 'Release to preview',
        hint: 'Photos or short videos supported',
        choose: 'Choose photo/video',
        limit: 'Upload a clear cat or dog moment',
        reading: 'Reading media',
        invalidType: 'This file cannot be translated yet. Try a photo or short video.',
        tooLarge: 'This file is a bit large. Try a lighter version.',
        failed: 'Upload failed. Please try again.'
      },
      example: {
        tag: 'Example',
        os: '"I am not zoning out. I am evaluating your treat-opening commitment."'
      },
      steps: {
        upload: 'Upload media',
        uploadText: 'Pick a clear photo or short video',
        confirm: 'Confirm the frame',
        confirmText: 'Make sure the main character is visible',
        result: 'Get the inner voice',
        resultText: 'Receive a shareable little translation'
      },
      preview: {
        step: 'Preview',
        flow: 'Upload / Analyze / Result',
        title: 'Is this the one to translate?',
        desc: 'Make sure there is a clear cat or dog in the frame before translating.',
        note: 'If the subject is tiny or too dark, the result may be less accurate.',
        start: 'Translate',
        starting: 'Starting',
        reselect: 'Choose again',
        loading: 'Preparing preview',
        failed: 'Preview failed. Please choose another file.'
      },
      analyzing: {
        title: 'Listening to those tiny feelings',
        line1: 'Checking eyes, ears, posture...',
        line2: 'Drafting an inner monologue...',
        slow: 'Still analyzing. This may take a little longer.',
        change: 'Choose another'
      },
      result: {
        tag: 'Translation result',
        heading: 'It might be thinking:',
        clues: 'Clues from the frame',
        share: 'Share result',
        retry: 'Upload again',
        confidence: 'Confidence',
        mediaUnavailable: 'Media preview unavailable'
      },
      unavailable: {
        title: 'No clear cat or dog found',
        desc: 'Please upload a photo or short video with a visible cat or dog.',
        qualityTitle: 'This one is hiding too well',
        qualityDesc: 'Try a brighter, clearer, closer shot.',
        unknownTitle: 'This is hard to read',
        unknownDesc: 'Try another cat or dog frame with a clearer subject.',
        upload: 'Upload again',
        home: 'Back home'
      },
      error: {
        title: 'Translation failed',
        desc: 'The network may be unstable, or this frame cannot be processed right now.',
        retry: 'Retry',
        upload: 'Upload again',
        network: 'The network seems interrupted. Please retry.'
      },
      share: {
        title: 'Share this inner voice',
        copy: 'Copy text',
        copied: 'Copied',
        close: 'Close',
        opened: 'Share opened',
        fallback: 'Sharing failed. You can copy the text.',
        copyFailed: 'Copy failed. Please select the text manually.'
      }
    },
    'zh-CN': {
      app: {
        brand: '宠物情绪翻译机',
        title: '上传一张猫狗表情，翻译它的内心OS',
        subtitle: '照片或短视频都可以，结果只为好玩。',
        language: 'English',
        github: 'GitHub'
      },
      upload: {
        prompt: '把猫猫狗狗放进来',
        dragPrompt: '松手开始预览',
        hint: '支持照片或短视频',
        choose: '选择照片/视频',
        limit: '请上传清晰的猫或狗画面',
        reading: '正在读取媒体',
        invalidType: '这个文件暂时不能翻译，请换一张照片或短视频。',
        tooLarge: '文件有点大，请换一个更轻的版本。',
        failed: '上传没成功，请再试一次。'
      },
      example: {
        tag: '示例',
        os: '“我不是发呆，我是在评估你开罐头的诚意。”'
      },
      steps: {
        upload: '上传媒体',
        uploadText: '选择清晰照片或短视频',
        confirm: '确认画面',
        confirmText: '看一眼是不是那位主角',
        result: '生成内心OS',
        resultText: '得到一句适合分享的翻译'
      },
      preview: {
        step: '预览确认',
        flow: '上传 / 分析 / 结果',
        title: '这就是要翻译的那位吗？',
        desc: '确认画面里有清晰的猫或狗，再开始翻译。',
        note: '如果主体太小或太暗，结果可能不准。',
        start: '开始翻译',
        starting: '开始中',
        reselect: '重新选择',
        loading: '准备预览中',
        failed: '预览失败，请重新选择。'
      },
      analyzing: {
        title: '正在听懂它的小情绪',
        line1: '看看眼神、耳朵和姿态...',
        line2: '正在整理一段内心OS...',
        slow: '还在分析，可能需要再等一下。',
        change: '换一张'
      },
      result: {
        tag: '翻译结果',
        heading: '它可能正在想：',
        clues: '从这些线索看出来',
        share: '分享结果',
        retry: '重新上传',
        confidence: '可信度',
        mediaUnavailable: '媒体预览不可用'
      },
      unavailable: {
        title: '这次没认出猫猫狗狗',
        desc: '请上传画面里有猫或狗的照片/短视频。',
        qualityTitle: '它藏得有点深',
        qualityDesc: '换一张更亮、更清晰、主体更近的画面试试。',
        unknownTitle: '这张有点难判断',
        unknownDesc: '请换一张主体更清楚的猫狗画面。',
        upload: '重新上传',
        home: '回到首页'
      },
      error: {
        title: '这次没翻译出来',
        desc: '可能是网络不稳，或者画面暂时无法处理。',
        retry: '重试',
        upload: '重新上传',
        network: '网络好像断了一下，请重试。'
      },
      share: {
        title: '分享这句内心OS',
        copy: '复制文案',
        copied: '已复制',
        close: '关闭',
        opened: '分享已打开',
        fallback: '分享失败，可复制文案。',
        copyFailed: '复制失败，请手动选择文字。'
      }
    }
  }
})
