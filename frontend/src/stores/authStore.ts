import { defineStore } from 'pinia'
import { ref } from 'vue'
import type { AuthCheckResponse, CaptchaResponse } from '@/types'
import { login, logout, checkAuth, getCaptcha, setToken, clearToken, getToken } from '@/api'

export const useAuthStore = defineStore('auth', () => {
  // 状态
  const isAuthenticated = ref(false)
  const allowAnonymous = ref(false)  // 默认不允许匿名访问，需要先检查后端配置
  const loading = ref(false)
  const requireCaptcha = ref(false)
  const captchaImage = ref('')
  const captchaId = ref('')
  const errorMessage = ref('')
  const username = ref('')  // 新增：存储当前登录的用户名

  // 方法
  async function checkAuthStatus() {
    try {
      const response = await checkAuth()
      isAuthenticated.value = response.authenticated
      allowAnonymous.value = response.allow_anonymous
      return response
    } catch (error) {
      console.error('Failed to check auth status:', error)
      // 如果检查失败，默认不允许匿名访问（安全优先）
      isAuthenticated.value = false
      allowAnonymous.value = false
      return { authenticated: false, allow_anonymous: false }
    }
  }

  async function loginUser(loginUsername: string, password: string, captcha?: string) {
    loading.value = true
    errorMessage.value = ''
    
    try {
      const response = await login({
        username: loginUsername,
        password,
        captcha_id: captchaId.value || undefined,
        captcha
      })
      
      if (response.success && response.token) {
        setToken(response.token)
        isAuthenticated.value = true
        username.value = response.username || loginUsername  // 存储用户名
        requireCaptcha.value = false
        captchaImage.value = ''
        captchaId.value = ''
        return true
      } else {
        errorMessage.value = response.message
        requireCaptcha.value = response.require_captcha
        
        // 如果需要验证码，获取验证码
        if (response.require_captcha) {
          await fetchCaptcha()
        }
        
        return false
      }
    } catch (error) {
      errorMessage.value = '登录失败，请稍后重试'
      return false
    } finally {
      loading.value = false
    }
  }

  async function fetchCaptcha() {
    try {
      const response = await getCaptcha()
      captchaId.value = response.captcha_id
      captchaImage.value = response.captcha_image
    } catch (error) {
      console.error('Failed to fetch captcha:', error)
    }
  }

  async function logoutUser() {
    try {
      await logout()
    } catch (error) {
      console.error('Logout error:', error)
    }
    
    clearToken()
    isAuthenticated.value = false
    username.value = ''  // 清除用户名
    requireCaptcha.value = false
    captchaImage.value = ''
    captchaId.value = ''
  }

  function clearError() {
    errorMessage.value = ''
  }

  // 初始化时检查认证状态
  async function init() {
    await checkAuthStatus()
  }

  return {
    isAuthenticated,
    allowAnonymous,
    loading,
    requireCaptcha,
    captchaImage,
    captchaId,
    errorMessage,
    username,  // 新增：导出username
    checkAuthStatus,
    loginUser,
    logoutUser,
    fetchCaptcha,
    clearError,
    init
  }
})