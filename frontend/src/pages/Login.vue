<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
import { User, Lock, Key } from '@element-plus/icons-vue'
import { useAuthStore } from '@/stores/authStore'

const router = useRouter()
const authStore = useAuthStore()

// 表单数据
const username = ref('')
const password = ref('')
const captchaInput = ref('')

// 提交登录
async function handleLogin() {
  if (!username.value.trim()) {
    ElMessage.warning('请输入用户名')
    return
  }
  
  if (!password.value.trim()) {
    ElMessage.warning('请输入密码')
    return
  }
  
  if (authStore.requireCaptcha && !captchaInput.value.trim()) {
    ElMessage.warning('请输入验证码')
    return
  }
  
  const success = await authStore.loginUser(
    username.value.trim(),
    password.value.trim(),
    captchaInput.value.trim()
  )
  
  if (success) {
    ElMessage.success('登录成功')
    router.push('/')
  } else if (authStore.errorMessage) {
    ElMessage.error(authStore.errorMessage)
    // 清空密码和验证码
    password.value = ''
    captchaInput.value = ''
  }
}

// 刷新验证码
async function refreshCaptcha() {
  await authStore.fetchCaptcha()
  captchaInput.value = ''
}

// 初始化
onMounted(async () => {
  await authStore.checkAuthStatus()
  
  // 如果允许匿名访问，直接跳转到主页
  if (authStore.allowAnonymous) {
    router.push('/')
  }
})
</script>

<template>
  <div class="login-page">
    <div class="login-container">
      <div class="login-header">
        <h1>ToFu Http</h1>
        <p>局域网文件共享服务器</p>
      </div>
      
      <el-form class="login-form" @submit.prevent="handleLogin">
        <el-form-item>
          <el-input
            v-model="username"
            placeholder="用户名"
            :prefix-icon="User"
            size="large"
          />
        </el-form-item>
        
        <el-form-item>
          <el-input
            v-model="password"
            type="password"
            placeholder="密码"
            :prefix-icon="Lock"
            size="large"
            show-password
          />
        </el-form-item>
        
        <!-- 验证码 -->
        <el-form-item v-if="authStore.requireCaptcha">
          <div class="captcha-container">
            <el-input
              v-model="captchaInput"
              placeholder="验证码"
              :prefix-icon="Key"
              size="large"
              maxlength="4"
              class="captcha-input"
            />
            <div class="captcha-image" @click="refreshCaptcha">
              <img 
                v-if="authStore.captchaImage" 
                :src="authStore.captchaImage" 
                alt="验证码"
              />
              <el-button 
                v-else 
                size="small" 
                @click="refreshCaptcha"
              >
                获取验证码
              </el-button>
            </div>
          </div>
          <div class="captcha-hint">点击图片刷新验证码</div>
        </el-form-item>
        
        <el-form-item>
          <el-button
            type="primary"
            size="large"
            :loading="authStore.loading"
            @click="handleLogin"
            class="login-btn"
          >
            登录
          </el-button>
        </el-form-item>
        
        <el-form-item v-if="authStore.errorMessage">
          <el-text type="danger" class="error-message">
            {{ authStore.errorMessage }}
          </el-text>
        </el-form-item>
      </el-form>
      
      <div class="login-footer">
        <p>错误超过3次需要验证码</p>
      </div>
    </div>
  </div>
</template>

<style scoped>
.login-page {
  min-height: 100vh;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--bg-page);
  padding: 20px;
}

.login-container {
  width: 100%;
  max-width: 400px;
  background: var(--bg-card);
  border-radius: var(--radius-lg);
  padding: 40px 30px;
  box-shadow: var(--shadow-light);
  border: 1px solid var(--border-lighter);
}

.login-header {
  text-align: center;
  margin-bottom: 30px;
}

.login-header h1 {
  font-size: 28px;
  color: var(--text-primary);
  margin-bottom: 8px;
}

.login-header p {
  font-size: 14px;
  color: var(--text-secondary);
}

.login-form {
  width: 100%;
}

.login-form .el-form-item {
  margin-bottom: 20px;
}

.login-form .el-input {
  width: 100%;
}

.captcha-container {
  display: flex;
  gap: 12px;
  width: 100%;
  align-items: center;
}

.captcha-input {
  flex: 1;
}

.captcha-image {
  width: 100px;
  height: 32px;
  display: flex;
  align-items: center;
  justify-content: center;
  border: 1px solid var(--border-base);
  border-radius: var(--radius-md);
  cursor: pointer;
  overflow: hidden;
  background: var(--bg-page);
  transition: all 0.2s;
}

.captcha-image:hover {
  border-color: var(--primary-color);
}

.captcha-image img {
  width: 100%;
  height: 100%;
  object-fit: contain;
}

.captcha-hint {
  font-size: 12px;
  color: var(--text-secondary);
  margin-top: 8px;
  text-align: center;
}

.login-btn {
  width: 100%;
  height: 44px;
  font-size: 16px;
  border-radius: var(--radius-md);
}

.error-message {
  text-align: center;
  width: 100%;
}

.login-footer {
  text-align: center;
  margin-top: 20px;
  color: var(--text-secondary);
  font-size: 12px;
}

/* 响应式设计 */
@media (max-width: 480px) {
  .login-container {
    padding: 30px 20px;
  }
  
  .login-header h1 {
    font-size: 24px;
  }
  
  .captcha-container {
    flex-direction: column;
    gap: 8px;
  }
  
  .captcha-image {
    width: 100%;
    height: 50px;
  }
  
  .captcha-hint {
    display: none;
  }
}

/* 深色模式 */
.dark .login-page {
  background: var(--bg-page);
}

.dark .login-container {
  background: var(--bg-card);
  border-color: var(--border-base);
}

.dark .captcha-image {
  background: var(--bg-page);
}
</style>