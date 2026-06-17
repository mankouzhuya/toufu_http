// 文件项
export interface FileItem {
  name: string
  path: string
  is_dir: boolean
  size: number
  modified: string
  created?: string
  extension?: string
  mime_type?: string
}

// 文件列表响应
export interface FileListResponse {
  items: FileItem[]
  current_path: string
  parent_path?: string
  total: number
}

// 搜索请求
export interface SearchRequest {
  query: string
  path?: string
  search_type: 'all' | 'file' | 'folder'
  recursive: boolean
}

// 搜索结果
export interface SearchResult {
  items: FileItem[]
  query: string
  total: number
}

// API响应包装
export interface ApiResponse<T> {
  success: boolean
  data?: T
  error?: string
  message?: string
}

// 重命名请求
export interface RenameRequest {
  old_name: string
  new_name: string
  path?: string
}

// 删除请求
export interface DeleteRequest {
  items: DeleteItem[]
}

export interface DeleteItem {
  name: string
  path?: string
  is_dir: boolean
}

// 创建文件夹请求
export interface CreateFolderRequest {
  name: string
  path?: string
}

// 批量下载请求
export interface BatchDownloadRequest {
  items: BatchDownloadItem[]
}

export interface BatchDownloadItem {
  name: string
  path?: string
  is_dir: boolean
}

// 认证相关类型
export interface User {
  username: string
  password: string
}

export interface AuthConfig {
  allow_anonymous: boolean
  users: User[]
}

export interface LoginRequest {
  username: string
  password: string
  captcha_id?: string
  captcha?: string
}

export interface LoginResponse {
  success: boolean
  token?: string
  message: string
  require_captcha: boolean
  username?: string
}

export interface CaptchaResponse {
  captcha_id: string
  captcha_image: string
}

export interface AuthCheckResponse {
  authenticated: boolean
  allow_anonymous: boolean
}