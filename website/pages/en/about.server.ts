import { defineHead } from 'void'

export const head = defineHead(() => ({
  title: 'About the author',
  meta: [
    {
      name: 'description',
      content:
        'Erkam Yaman is an OSS maintainer in Istanbul, the founder of Rust Anything and the developer of Rustify. He also contributes to Angular.',
    },
  ],
}))
