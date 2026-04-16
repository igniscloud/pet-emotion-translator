import { createRouter, createWebHistory } from 'vue-router'

import TranslatorView from './views/TranslatorView.vue'

export const router = createRouter({
  history: createWebHistory(),
  routes: [
    {
      path: '/',
      name: 'home',
      component: TranslatorView
    },
    {
      path: '/:pathMatch(.*)*',
      redirect: '/'
    }
  ]
})
