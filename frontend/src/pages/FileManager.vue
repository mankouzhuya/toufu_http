<script setup lang="ts">
import { ref, onMounted, computed } from 'vue'
import { useRouter } from 'vue-router'
import { ElMessage, ElMessageBox } from 'element-plus'
import { 
  Folder, Document, Upload, Download, Delete, 
  Search, FolderAdd, Refresh, MoreFilled, Sunny, Moon, Close, FullScreen, User, SwitchButton, ArrowDown
} from '@element-plus/icons-vue'
import { useFileStore } from '@/stores/fileStore'
import { useThemeStore } from '@/stores/themeStore'
import { useAuthStore } from '@/stores/authStore'
import { 
  renameFile, deleteFiles, 
  createFolder, downloadFile, batchDownload, previewFile 
} from '@/api'
import type { FileItem, RenameRequest, DeleteRequest, CreateFolderRequest } from '@/types'
import FileList from '@/components/FileList.vue'
import BreadcrumbNav from '@/components/BreadcrumbNav.vue'
import UploadDialog from '@/components/UploadDialog.vue'

const fileStore = useFileStore()
const themeStore = useThemeStore()
const authStore = useAuthStore()
const router = useRouter()

// 状态
const showUploadDialog = ref(false)
const showCreateFolderDialog = ref(false)
const showRenameDialog = ref(false)
const showPreviewDialog = ref(false)
const newFolderName = ref('')
const renameItem = ref<FileItem | null>(null)
const newFileName = ref('')
const searchQuery = ref('')
const viewMode = ref<'list' | 'grid'>('list')

// 预览状态
const previewUrl = ref('')
const previewType = ref('')
const previewName = ref('')
const previewPath = ref('')
const previewLoading = ref(false)
const previewError = ref('')
const isImage = computed(() => previewType.value.startsWith('image/'))
const isVideo = computed(() => 
  previewType.value.startsWith('video/') || 
  previewType.value.includes('mp4') ||
  previewType.value.includes('webm') ||
  previewType.value.includes('ogg') ||
  previewType.value.includes('mov') ||
  previewType.value.includes('avi') ||
  previewType.value.includes('mkv')
)
const isText = computed(() => 
  previewType.value.startsWith('text/') || 
  previewType.value.includes('json') ||
  previewType.value.includes('javascript') ||
  previewType.value.includes('xml')
)
const isPDF = computed(() => previewType.value === 'application/pdf')
const isPreviewable = computed(() => isImage.value || isVideo.value || isText.value || isPDF.value)
const textContent = ref('')
const videoRef = ref<HTMLVideoElement | null>(null)

// 计算属性
const selectedCount = computed(() => fileStore.selectedFiles.length)

// 初始化
onMounted(() => {
  fileStore.loadFiles()
})

// 方法
function handlePathChange(path: string) {
  fileStore.loadFiles(path)
}

function handleRefresh() {
  fileStore.loadFiles(fileStore.currentPath)
}

function handleUpload() {
  showUploadDialog.value = true
}

function handleUploadSuccess() {
  fileStore.loadFiles(fileStore.currentPath)
}

function handleCreateFolder() {
  showCreateFolderDialog.value = true
  newFolderName.value = ''
}

async function confirmCreateFolder() {
  if (!newFolderName.value.trim()) {
    ElMessage.warning('请输入文件夹名称')
    return
  }

  try {
    const request: CreateFolderRequest = {
      name: newFolderName.value.trim(),
      path: fileStore.currentPath,
    }
    const response = await createFolder(request)
    if (response.success) {
      ElMessage.success('文件夹创建成功')
      fileStore.loadFiles(fileStore.currentPath)
    } else {
      ElMessage.error(response.error || '创建失败')
    }
  } catch (error) {
    ElMessage.error('创建失败')
  }
  showCreateFolderDialog.value = false
}

function handleRename(item: FileItem) {
  renameItem.value = item
  newFileName.value = item.name
  showRenameDialog.value = true
}

async function confirmRename() {
  if (!newFileName.value.trim()) {
    ElMessage.warning('请输入新名称')
    return
  }

  if (!renameItem.value) return

  try {
    const request: RenameRequest = {
      old_name: renameItem.value.name,
      new_name: newFileName.value.trim(),
      path: fileStore.currentPath,
    }
    const response = await renameFile(request)
    if (response.success) {
      ElMessage.success('重命名成功')
      fileStore.loadFiles(fileStore.currentPath)
    } else {
      ElMessage.error(response.error || '重命名失败')
    }
  } catch (error) {
    ElMessage.error('重命名失败')
  }
  showRenameDialog.value = false
  renameItem.value = null
}

async function handleDelete(item?: FileItem) {
  const itemsToDelete = item ? [item] : fileStore.selectedFiles
  
  if (itemsToDelete.length === 0) {
    ElMessage.warning('请选择要删除的文件')
    return
  }

  try {
    await ElMessageBox.confirm(
      `确定要删除 ${itemsToDelete.length} 个项目吗？`,
      '删除确认',
      { type: 'warning' }
    )

    const request: DeleteRequest = {
      items: itemsToDelete.map(f => ({
        name: f.name,
        path: fileStore.currentPath,
        is_dir: f.is_dir,
      })),
    }
    const response = await deleteFiles(request)
    if (response.success) {
      ElMessage.success('删除成功')
      fileStore.clearSelection()
      fileStore.loadFiles(fileStore.currentPath)
    } else {
      ElMessage.error(response.error || '删除失败')
    }
  } catch {
    // 用户取消
  }
}

function handleDownload(item?: FileItem) {
  if (item) {
    const url = downloadFile(item.path)
    window.open(url, '_blank')
  } else if (fileStore.selectedFiles.length > 0) {
    handleBatchDownload()
  }
}

async function handleBatchDownload() {
  if (fileStore.selectedFiles.length === 0) {
    ElMessage.warning('请选择要下载的文件')
    return
  }

  try {
    const blob = await batchDownload({
      items: fileStore.selectedFiles.map(f => ({
        name: f.name,
        path: fileStore.currentPath,
        is_dir: f.is_dir,
      })),
    })
    
    const url = window.URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = 'download.zip'
    a.click()
    window.URL.revokeObjectURL(url)
  } catch (error) {
    ElMessage.error('下载失败')
  }
}

// 根据文件名判断是否是视频
function isVideoFile(filename: string): boolean {
  const ext = filename.toLowerCase().split('.').pop() || ''
  return ['mp4', 'webm', 'ogg', 'mov', 'avi', 'mkv', 'm4v', 'wmv', 'flv'].includes(ext)
}

// 根据文件名判断是否是图片
function isImageFile(filename: string): boolean {
  const ext = filename.toLowerCase().split('.').pop() || ''
  return ['jpg', 'jpeg', 'png', 'gif', 'bmp', 'webp', 'svg', 'ico'].includes(ext)
}

// 根据文件名判断是否是PDF
function isPDFFile(filename: string): boolean {
  const ext = filename.toLowerCase().split('.').pop() || ''
  return ext === 'pdf'
}

// 根据文件名判断是否是文本
function isTextFile(filename: string): boolean {
  const ext = filename.toLowerCase().split('.').pop() || ''
  return ['txt', 'md', 'json', 'js', 'ts', 'html', 'css', 'xml', 'yaml', 'yml', 'ini', 'conf', 'log', 'csv'].includes(ext)
}

async function handlePreview(item: FileItem) {
  previewLoading.value = true
  previewError.value = ''
  textContent.value = ''
  previewName.value = item.name
  previewPath.value = item.path
  showPreviewDialog.value = true

  const url = previewFile(item.path)
  previewUrl.value = url

  // 根据文件名预先判断类型，避免不必要的fetch
  if (isVideoFile(item.name)) {
    previewType.value = 'video/' + item.name.toLowerCase().split('.').pop()
    previewLoading.value = false
    return
  }

  if (isImageFile(item.name)) {
    previewType.value = 'image/' + item.name.toLowerCase().split('.').pop()
    previewLoading.value = false
    return
  }

  if (isPDFFile(item.name)) {
    previewType.value = 'application/pdf'
    previewLoading.value = false
    return
  }

  // 文本文件需要fetch获取内容
  if (isTextFile(item.name)) {
    try {
      const response = await fetch(url)
      if (!response.ok) {
        throw new Error('加载失败')
      }
      previewType.value = response.headers.get('content-type') || 'text/plain'
      textContent.value = await response.text()
    } catch (e) {
      previewError.value = '加载文件失败'
      ElMessage.error('加载文件失败')
    } finally {
      previewLoading.value = false
    }
    return
  }

  // 其他文件尝试fetch获取content-type
  try {
    const response = await fetch(url, { method: 'HEAD' })
    if (!response.ok) {
      throw new Error('加载失败')
    }
    previewType.value = response.headers.get('content-type') || ''
  } catch (e) {
    previewError.value = '加载文件失败'
    ElMessage.error('加载文件失败')
  } finally {
    previewLoading.value = false
  }
}

// 视频全屏功能（兼容各浏览器）
function toggleFullscreen() {
  const video = videoRef.value
  if (!video) return
  
  // 检查是否已全屏
  const isFullscreen = document.fullscreenElement || 
    (document as any).webkitFullscreenElement ||
    (document as any).mozFullScreenElement
  
  if (isFullscreen) {
    // 退出全屏
    if (document.exitFullscreen) {
      document.exitFullscreen()
    } else if ((document as any).webkitExitFullscreen) {
      (document as any).webkitExitFullscreen()
    } else if ((document as any).mozCancelFullScreen) {
      (document as any).mozCancelFullScreen()
    }
  } else {
    // 进入全屏
    if (video.requestFullscreen) {
      video.requestFullscreen()
    } else if ((video as any).webkitRequestFullscreen) {
      (video as any).webkitRequestFullscreen()
    } else if ((video as any).webkitEnterFullscreen) {
      // iOS Safari
      (video as any).webkitEnterFullscreen()
    } else if ((video as any).mozRequestFullScreen) {
      (video as any).mozRequestFullScreen()
    } else if ((video as any).msRequestFullscreen) {
      (video as any).msRequestFullscreen()
    }
  }
}

function handlePreviewClose() {
  previewUrl.value = ''
  previewType.value = ''
  previewName.value = ''
  previewPath.value = ''
  textContent.value = ''
  previewError.value = ''
}

// 下载预览文件
function downloadPreviewFile() {
  if (previewPath.value) {
    const url = downloadFile(previewPath.value)
    window.open(url, '_blank')
  }
}

function handleSearch() {
  if (searchQuery.value.trim()) {
    window.location.href = `/search?query=${encodeURIComponent(searchQuery.value.trim())}`
  }
}

// 退出登录
async function handleLogout() {
  try {
    await ElMessageBox.confirm(
      '确定要退出登录吗？',
      '退出确认',
      { type: 'warning' }
    )
    
    await authStore.logoutUser()
    ElMessage.success('已退出登录')
    router.push('/login')
  } catch {
    // 用户取消
  }
}

// 用户下拉菜单命令处理
function handleUserCommand(command: string) {
  if (command === 'logout') {
    handleLogout()
  }
}
</script>

<template>
  <div class="file-manager">
    <!-- 顶部工具栏 - 搜索和功能按钮合并 -->
    <div class="toolbar">
      <!-- 用户信息区域 -->
      <div class="toolbar-user" v-if="!authStore.allowAnonymous && authStore.isAuthenticated">
        <el-dropdown trigger="click" @command="handleUserCommand">
          <div class="user-dropdown-trigger">
            <el-icon class="user-icon"><User /></el-icon>
            <span class="user-name">{{ authStore.username }}</span>
            <el-icon class="arrow-icon"><ArrowDown /></el-icon>
          </div>
          <template #dropdown>
            <el-dropdown-menu>
              <el-dropdown-item command="logout" :icon="SwitchButton">
                退出登录
              </el-dropdown-item>
            </el-dropdown-menu>
          </template>
        </el-dropdown>
      </div>
      
      <!-- 搜索栏 -->
      <div class="toolbar-search">
        <el-input
          v-model="searchQuery"
          placeholder="搜索文件..."
          :prefix-icon="Search"
          @keyup.enter="handleSearch"
          class="search-input"
        />
        <el-button type="primary" @click="handleSearch" class="search-btn">
          搜索
        </el-button>
      </div>
      
      <!-- 功能按钮 -->
      <div class="toolbar-actions">
        <el-button type="primary" :icon="Upload" @click="handleUpload">
          上传
        </el-button>
        <el-button :icon="FolderAdd" @click="handleCreateFolder">
          新建文件夹
        </el-button>
        <el-button :icon="Refresh" @click="handleRefresh">
          刷新
        </el-button>
        <el-button 
          :icon="Download" 
          :disabled="!fileStore.hasSelection"
          @click="handleDownload()"
        >
          批量下载
        </el-button>
        <el-button 
          :icon="Delete" 
          :disabled="!fileStore.hasSelection"
          @click="handleDelete()"
        >
          删除
        </el-button>
        <el-button @click="themeStore.toggleTheme" class="theme-btn">
          <el-icon>
            <Moon v-if="themeStore.isDark" />
            <Sunny v-else />
          </el-icon>
        </el-button>
      </div>
    </div>

    <!-- 面包屑导航 -->
    <BreadcrumbNav 
      :items="fileStore.breadcrumbItems" 
      @change="handlePathChange"
    />

    <!-- 文件列表 -->
    <FileList
      :files="fileStore.files"
      :loading="fileStore.loading"
      :selected="fileStore.selectedFiles"
      @select="fileStore.selectFile"
      @open="handlePathChange"
      @rename="handleRename"
      @delete="handleDelete"
      @download="handleDownload"
      @preview="handlePreview"
    />

    <!-- 上传对话框 -->
    <UploadDialog
      v-model="showUploadDialog"
      :current-path="fileStore.currentPath"
      @upload-success="handleUploadSuccess"
    />

    <!-- 创建文件夹对话框 -->
    <el-dialog
      v-model="showCreateFolderDialog"
      title="新建文件夹"
      width="400px"
    >
      <el-input
        v-model="newFolderName"
        placeholder="请输入文件夹名称"
      />
      <template #footer>
        <el-button @click="showCreateFolderDialog = false">取消</el-button>
        <el-button type="primary" @click="confirmCreateFolder">确定</el-button>
      </template>
    </el-dialog>

    <!-- 重命名对话框 -->
    <el-dialog
      v-model="showRenameDialog"
      title="重命名"
      width="400px"
    >
      <el-input
        v-model="newFileName"
        placeholder="请输入新名称"
      />
      <template #footer>
        <el-button @click="showRenameDialog = false">取消</el-button>
        <el-button type="primary" @click="confirmRename">确定</el-button>
      </template>
    </el-dialog>

    <!-- 预览对话框 -->
    <el-dialog
      v-model="showPreviewDialog"
      :title="previewName"
      width="90%"
      top="5vh"
      :close-on-click-modal="true"
      @close="handlePreviewClose"
      class="preview-dialog"
      append-to-body
    >
      <div class="preview-container">
        <!-- 加载状态 -->
        <div v-if="previewLoading" class="preview-loading">
          <el-icon class="is-loading" :size="32"><Document /></el-icon>
          <span>加载中...</span>
        </div>

        <!-- 错误状态 -->
        <div v-else-if="previewError" class="preview-error">
          <el-empty :description="previewError">
            <el-button type="primary" @click="showPreviewDialog = false">关闭</el-button>
          </el-empty>
        </div>

        <!-- 不支持预览 -->
        <div v-else-if="!isPreviewable" class="preview-unsupported">
          <el-empty description="此文件类型不支持预览">
            <el-button type="primary" @click="downloadPreviewFile()">下载文件</el-button>
          </el-empty>
        </div>

        <!-- 图片预览 -->
        <div v-else-if="isImage" class="preview-image">
          <img :src="previewUrl" :alt="previewName" />
        </div>

        <!-- 视频预览 -->
        <div v-else-if="isVideo" class="preview-video">
          <video ref="videoRef" :src="previewUrl" controls preload="metadata">
            您的浏览器不支持视频播放
          </video>
          <el-button class="fullscreen-btn" :icon="FullScreen" @click="toggleFullscreen" circle />
        </div>

        <!-- 文本预览 -->
        <div v-else-if="isText" class="preview-text">
          <pre>{{ textContent }}</pre>
        </div>

        <!-- PDF预览 -->
        <div v-else-if="isPDF" class="preview-pdf">
          <iframe :src="previewUrl" width="100%" height="100%"></iframe>
        </div>
        
        <!-- 兜底 -->
        <div v-else class="preview-empty">
          <el-empty description="无法预览此文件">
            <el-button type="primary" @click="downloadPreviewFile()">下载文件</el-button>
          </el-empty>
        </div>
      </div>

      <template #footer>
        <el-button @click="showPreviewDialog = false">关闭</el-button>
        <el-button type="primary" @click="downloadPreviewFile()">下载</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<style>
/* 全局样式 - 手机端按钮统一 */
@media (max-width: 768px) {
  /* 防止容器溢出 */
  .file-manager {
    overflow-x: hidden !important;
    max-width: 100vw !important;
  }
  
  .file-manager .toolbar {
    overflow: hidden !important;
    box-sizing: border-box !important;
    max-width: 100% !important;
  }
  
  .file-manager .toolbar-search {
    max-width: 100% !important;
    box-sizing: border-box !important;
  }
  
  .file-manager .toolbar-actions {
    display: grid !important;
    grid-template-columns: repeat(2, 1fr) !important;
    gap: 6px !important;
    width: 100% !important;
    max-width: 100% !important;
    box-sizing: border-box !important;
    padding: 0 !important;
    margin: 0 !important;
  }
  
  /* Grid子元素强制占一个格子 */
  .file-manager .toolbar-actions > * {
    grid-column: auto !important;
    grid-row: auto !important;
    min-width: 0 !important;
  }
  
  /* 完全统一所有按钮样式 */
  .file-manager .toolbar-actions .el-button {
    width: 100% !important;
    max-width: 100% !important;
    min-width: 0 !important;
    height: 42px !important;
    max-height: 42px !important;
    padding: 0 !important;
    margin: 0 !important;
    font-size: 13px !important;
    display: flex !important;
    justify-content: center !important;
    align-items: center !important;
    box-sizing: border-box !important;
    border-radius: 6px !important;
    line-height: 1 !important;
    overflow: hidden !important;
  }
  
  /* 覆盖Element Plus内部wrapper */
  .file-manager .toolbar-actions .el-button .el-button__wrapper {
    padding: 0 8px !important;
    margin: 0 !important;
    display: flex !important;
    justify-content: center !important;
    align-items: center !important;
    width: 100% !important;
    text-align: center !important;
    gap: 4px !important;
  }

  /* 处理图标容器 */
  .file-manager .toolbar-actions .el-button .el-button__icon {
    margin: 0 !important;
    padding: 0 !important;
    display: inline-flex !important;
    justify-content: center !important;
    align-items: center !important;
    flex-shrink: 0 !important;
  }

  .file-manager .toolbar-actions .el-button .el-icon {
    margin: 0 !important;
    font-size: 14px !important;
    line-height: 1 !important;
    flex-shrink: 0 !important;
  }

  .file-manager .toolbar-actions .el-button .el-button__text {
    font-size: 13px !important;
    white-space: nowrap !important;
    overflow: hidden !important;
    text-overflow: ellipsis !important;
    text-align: center !important;
    flex: 1 !important;
    display: inline-flex !important;
    justify-content: center !important;
    align-items: center !important;
  }

  /* 确保按钮文本节点居中 */
  .file-manager .toolbar-actions .el-button span:not(.el-icon):not(.el-button__text):not(.el-button__icon) {
    font-size: 13px !important;
    white-space: nowrap !important;
    overflow: hidden !important;
    text-overflow: ellipsis !important;
    text-align: center !important;
  }
}

@media (max-width: 480px) {
  .file-manager .toolbar-actions {
    gap: 4px !important;
  }
  
  .file-manager .toolbar-actions .el-button {
    height: 38px !important;
    max-height: 38px !important;
    font-size: 12px !important;
  }
  
  .file-manager .toolbar-actions .el-button span:not(.el-icon) {
    font-size: 12px !important;
  }
  
  .file-manager .toolbar-actions .el-button .el-icon {
    font-size: 13px !important;
  }
}
</style>

<style scoped>
.file-manager {
  padding: var(--spacing-lg);
  max-width: 1400px;
  margin: 0 auto;
}

.toolbar {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-md);
  margin-bottom: var(--spacing-md);
  padding: var(--spacing-md);
  background: var(--bg-card);
  border-radius: var(--radius-md);
  box-shadow: var(--shadow-base);
  border: 1px solid var(--border-lighter);
  transition: box-shadow var(--transition-base);
}

.toolbar:hover {
  box-shadow: var(--shadow-light);
}

/* 用户信息区域 */
.toolbar-user {
  display: flex;
  align-items: center;
  justify-content: flex-end;  /* 靠右对齐 */
  padding: var(--spacing-sm) var(--spacing-md);
  background: var(--bg-page);
  border: 1px solid var(--border-lighter);
  border-radius: var(--radius-md);
  margin-bottom: var(--spacing-sm);
}

.user-dropdown-trigger {
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  cursor: pointer;
  padding: var(--spacing-xs) var(--spacing-sm);
  border-radius: var(--radius-sm);
  transition: all 0.2s;
}

.user-dropdown-trigger:hover {
  background: var(--bg-hover);
}

.user-icon {
  font-size: 20px;
  color: var(--primary-color);
}

.user-name {
  font-weight: 500;
  color: var(--text-primary);
}

.arrow-icon {
  font-size: 12px;
  color: var(--text-secondary);
  transition: transform 0.2s;
}

.user-dropdown-trigger:hover .arrow-icon {
  transform: rotate(180deg);
}

/* 搜索栏 */
.toolbar-search {
  display: flex;
  justify-content: flex-end;
  gap: var(--spacing-sm);
  align-items: center;
}

.search-input {
  width: 300px;
}

.search-btn {
  border-radius: var(--radius-md);
  font-weight: 500;
  transition: all var(--transition-base);
}

.search-btn:hover {
  transform: translateY(-1px);
  box-shadow: 0 4px 12px rgba(64, 158, 255, 0.3);
}

/* 功能按钮 */
.toolbar-actions {
  display: flex;
  justify-content: flex-end;
  gap: var(--spacing-sm);
  flex-wrap: wrap;
}

.toolbar-actions .el-button {
  border-radius: var(--radius-md);
  font-weight: 500;
  transition: all var(--transition-base);
}

.toolbar-actions .el-button--primary {
  background: var(--primary-color);
  border-color: var(--primary-color);
}

.toolbar-actions .el-button--primary:hover {
  background: var(--primary-hover);
  transform: translateY(-1px);
  box-shadow: 0 4px 12px rgba(64, 158, 255, 0.3);
}

.toolbar-actions .el-button:not(.el-button--primary):not(.is-disabled):hover {
  color: var(--primary-color);
  border-color: var(--primary-color);
  background: var(--primary-light);
}

.theme-btn {
  min-width: 40px;
}

/* Dialog styles */
.el-dialog {
  border-radius: var(--radius-lg);
}

.el-dialog__header {
  border-bottom: 1px solid var(--border-lighter);
}

.el-dialog__footer {
  border-top: 1px solid var(--border-lighter);
}

/* 预览对话框样式 */
.preview-dialog .el-dialog__body {
  padding: 0;
  height: calc(100vh - 120px);
  overflow: hidden;
}

.preview-container {
  height: 100%;
  overflow: hidden;
}

.preview-loading {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  height: 300px;
  gap: 12px;
}

.preview-error, .preview-unsupported {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 300px;
}

.preview-image {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 100%;
  padding: 16px;
  background: #f5f7fa;
  overflow: auto;
}

.preview-image img {
  max-width: 100%;
  max-height: 100%;
  object-fit: contain;
}

.preview-video {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 100%;
  padding: 16px;
  background: #1e1e1e;
  position: relative;
}

.preview-video video {
  max-width: 100%;
  max-height: 100%;
  border-radius: 8px;
}

.preview-video .fullscreen-btn {
  position: absolute;
  top: 20px;
  right: 20px;
  background: rgba(255, 255, 255, 0.8);
  border: none;
  color: #333;
  z-index: 10;
}

.preview-video .fullscreen-btn:hover {
  background: rgba(255, 255, 255, 1);
  color: var(--primary-color);
}

.preview-text {
  height: 100%;
  overflow: auto;
  padding: 16px;
  background: #1e1e1e;
}

.preview-text pre {
  margin: 0;
  white-space: pre-wrap;
  word-wrap: break-word;
  font-family: 'Courier New', monospace;
  font-size: 14px;
  line-height: 1.6;
  color: #d4d4d4;
}

.preview-pdf {
  height: 100%;
}

.preview-pdf iframe {
  border: none;
  border-radius: 0;
}

/* 响应式设计 - 平板 */
@media (max-width: 1024px) {
  .file-manager {
    padding: var(--spacing-md);
  }
  
  .search-input {
    width: 250px;
  }
}

/* 响应式设计 - 手机 */
@media (max-width: 768px) {
  .file-manager {
    padding: 6px;
  }
  
  .toolbar {
    padding: 6px;
    gap: 6px;
    margin-bottom: 6px;
  }
  
  /* 手机端搜索栏 */
  .toolbar-search {
    width: 100%;
    display: flex;
    gap: 6px;
  }
  
  .search-input {
    flex: 1;
    min-width: 0;
  }
  
  .search-btn {
    flex-shrink: 0;
    padding: 0 16px;
    height: 40px;
  }
  
  /* 手机端按钮网格布局 */
  .toolbar-actions {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 6px;
    width: 100%;
    padding: 0;
    margin: 0;
    max-width: 100%;
  }
}

/* 响应式设计 - 小手机 */
@media (max-width: 480px) {
  .file-manager {
    padding: 4px;
  }
  
  .toolbar {
    padding: 4px;
    gap: 4px;
    margin-bottom: 4px;
  }
  
  .toolbar-actions {
    gap: 4px;
  }
  
  .search-btn {
    padding: 0 12px;
    height: 38px;
  }
}
</style>