import { createRouter, createWebHistory } from 'vue-router'
import type { RouteRecordRaw } from 'vue-router'

const routes: RouteRecordRaw[] = [
  {
    path: '/login',
    name: 'Login',
    component: () => import('@/pages/Login.vue'),
    meta: { requiresAuth: false }
  },
  {
    path: '/',
    name: 'Home',
    component: () => import('@/pages/FileManager.vue'),
    meta: { requiresAuth: true }
  },
  {
    path: '/search',
    name: 'Search',
    component: () => import('@/pages/Search.vue'),
    meta: { requiresAuth: true }
  },
  {
    path: '/preview',
    name: 'Preview',
    component: () => import('@/pages/Preview.vue'),
    meta: { requiresAuth: true }
  },
]

const router = createRouter({
  history: createWebHistory(),
  routes,
})

// 路由守卫
router.beforeEach(async (to, _from, next) => {
  // 导入authStore
  const { useAuthStore } = await import('@/stores/authStore')
  const authStore = useAuthStore()
  
  // 检查认证状态
  if (!authStore.isAuthenticated && !authStore.allowAnonymous) {
    await authStore.checkAuthStatus()
  }
  
  // 如果路由需要认证
  if (to.meta.requiresAuth) {
    // 如果已认证或允许匿名访问，放行
    if (authStore.isAuthenticated || authStore.allowAnonymous) {
      next()
    } else {
      // 否则跳转到登录页
      next({ name: 'Login' })
    }
  } else {
    // 不需要认证的路由直接放行
    // 如果已认证且访问登录页，跳转到首页
    if (to.name === 'Login' && authStore.isAuthenticated) {
      next({ name: 'Home' })
    } else {
      next()
    }
  }
})

export default router