import axios from 'axios'
import type { 
  FileListResponse, 
  ApiResponse, 
  FileItem, 
  SearchRequest,
  SearchResult,
  RenameRequest,
  DeleteRequest,
  CreateFolderRequest,
  BatchDownloadRequest,
  LoginRequest,
  LoginResponse,
  CaptchaResponse,
  AuthCheckResponse,
  AuthConfig
} from '@/types'

const api = axios.create({
  baseURL: '/api',
  timeout: 30000,
})

// 请求拦截器 - 添加token到请求头
api.interceptors.request.use(
  (config) => {
    const token = getToken()
    if (token) {
      config.headers['authorization'] = token
    }
    return config
  },
  (error) => {
    return Promise.reject(error)
  }
)

// 响应拦截器 - 处理错误响应
api.interceptors.response.use(
  (response) => response,
  (error) => {
    // 如果是401错误，跳转到登录页面
    if (error.response && error.response.status === 401) {
      // 清除token
      clearToken()
      // 跳转到登录页面
      window.location.href = '/login'
      return Promise.reject(error)
    }
    // 如果有响应数据，将其格式化为ApiResponse格式
    if (error.response && error.response.data) {
      // 返回一个包含错误信息的"成功"响应，让业务代码处理
      return {
        ...error.response,
        data: error.response.data
      }
    }
    // 网络错误或其他错误
    return Promise.reject(error)
  }
)

// 获取文件列表
export async function getFiles(path?: string): Promise<ApiResponse<FileListResponse>> {
  const response = await api.get('/files', { params: { path } })
  return response.data
}

// 上传文件（使用更长的超时时间）
// 注意：不要手动设置Content-Type，让axios自动处理multipart/form-data的boundary
export async function uploadFiles(
  files: File[],
  path?: string,
  onProgress?: (percent: number) => void
): Promise<ApiResponse<FileItem[]>> {
  const formData = new FormData()
  files.forEach(file => formData.append('files', file))
  
  const response = await api.post('/files/upload', formData, {
    params: { path },
    // 不要手动设置Content-Type，axios会自动设置正确的multipart/form-data和boundary
    timeout: 10 * 60 * 1000, // 10分钟超时，适合大文件上传
    onUploadProgress: (progressEvent) => {
      if (progressEvent.total && onProgress) {
        const percentCompleted = Math.round(
          (progressEvent.loaded * 100) / progressEvent.total
        )
        onProgress(percentCompleted)
      }
    },
  })
  return response.data
}

// 下载文件
export function downloadFile(path: string): string {
  const token = getToken()
  const baseUrl = `/api/files/download?path=${encodeURIComponent(path)}`
  return token ? `${baseUrl}&token=${encodeURIComponent(token)}` : baseUrl
}

// 预览文件
export function previewFile(path: string): string {
  const token = getToken()
  const baseUrl = `/api/files/preview?path=${encodeURIComponent(path)}`
  return token ? `${baseUrl}&token=${encodeURIComponent(token)}` : baseUrl
}

// 重命名文件
export async function renameFile(request: RenameRequest): Promise<ApiResponse<FileItem>> {
  const response = await api.put('/files/rename', request)
  return response.data
}

// 删除文件
export async function deleteFiles(request: DeleteRequest): Promise<ApiResponse<string[]>> {
  const response = await api.delete('/files/delete', { data: request })
  return response.data
}

// 创建文件夹
export async function createFolder(request: CreateFolderRequest): Promise<ApiResponse<FileItem>> {
  const response = await api.post('/folders', request)
  return response.data
}

// 重命名文件夹
export async function renameFolder(request: RenameRequest): Promise<ApiResponse<FileItem>> {
  const response = await api.put('/folders/rename', request)
  return response.data
}

// 删除文件夹
export async function deleteFolder(path: string): Promise<ApiResponse<string>> {
  const response = await api.delete('/folders/delete', { params: { path } })
  return response.data
}

// 搜索文件
export async function searchFiles(request: SearchRequest): Promise<ApiResponse<SearchResult>> {
  const response = await api.get('/search', { params: request })
  return response.data
}

// 批量下载
export async function batchDownload(request: BatchDownloadRequest): Promise<Blob> {
  const response = await api.post('/download/batch', request, {
    responseType: 'blob',
    timeout: 10 * 60 * 1000, // 10分钟超时
  })
  return response.data
}

// 认证相关API

// 登录
export async function login(request: LoginRequest): Promise<LoginResponse> {
  const clientId = getClientId()
  const response = await api.post('/auth/login', request, {
    headers: { 'x-client-id': clientId }
  })
  return response.data
}

// 获取验证码
export async function getCaptcha(): Promise<CaptchaResponse> {
  const clientId = getClientId()
  const response = await api.get('/auth/captcha', {
    headers: { 'x-client-id': clientId }
  })
  return response.data
}

// 登出
export async function logout(): Promise<ApiResponse<void>> {
  const token = getToken()
  const response = await api.post('/auth/logout', {}, {
    headers: { 'authorization': token }
  })
  return response.data
}

// 检查认证状态
export async function checkAuth(): Promise<AuthCheckResponse> {
  const token = getToken()
  const response = await api.get('/auth/check', {
    headers: { 'authorization': token }
  })
  return response.data
}

// 获取认证配置
export async function getAuthConfig(): Promise<ApiResponse<AuthConfig>> {
  const response = await api.get('/auth/config')
  return response.data
}

// Token管理
export function getToken(): string {
  return localStorage.getItem('auth_token') || ''
}

export function setToken(token: string): void {
  localStorage.setItem('auth_token', token)
}

export function clearToken(): void {
  localStorage.removeItem('auth_token')
}

// Client ID管理（用于验证码追踪）
function getClientId(): string {
  let clientId = localStorage.getItem('client_id')
  if (!clientId) {
    clientId = Math.random().toString(36).substring(2) + Date.now().toString(36)
    localStorage.setItem('client_id', clientId)
  }
  return clientId
}