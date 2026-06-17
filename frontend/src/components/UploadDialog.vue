<script setup lang="ts">
import { ref, computed, watch } from 'vue'
import { Upload, Document, CircleCheck, CircleClose, Loading } from '@element-plus/icons-vue'
import { ElMessage } from 'element-plus'
import { uploadFiles } from '@/api'
import type { FileItem } from '@/types'

// Props
const props = defineProps<{
  modelValue: boolean
  currentPath?: string
}>()

// Emits
const emit = defineEmits<{
  'update:modelValue': [value: boolean]
  'upload-success': [files: FileItem[]]
}>()

// 上传状态类型
type UploadStatus = 'idle' | 'uploading' | 'success' | 'error'

// 状态
const fileList = ref<File[]>([])
const isDragging = ref(false)
const uploadProgress = ref(0)
const uploadStatus = ref<UploadStatus>('idle')
const uploadSpeed = ref(0)
const uploadedSize = ref(0)
const errorMessage = ref('')
const uploadedFiles = ref<FileItem[]>([])

// 上传开始时间，用于计算速度
let uploadStartTime = 0
let lastUploadedBytes = 0
let lastUpdateTime = 0

// 计算属性
const visible = computed({
  get: () => props.modelValue,
  set: (value) => emit('update:modelValue', value),
})

const totalSize = computed(() => {
  return fileList.value.reduce((sum, file) => sum + file.size, 0)
})

const remainingTime = computed(() => {
  if (uploadSpeed.value <= 0 || uploadProgress.value >= 100) return ''
  const remainingBytes = totalSize.value - uploadedSize.value
  const seconds = Math.ceil(remainingBytes / uploadSpeed.value)
  if (seconds < 60) return `${seconds}秒`
  if (seconds < 3600) return `${Math.floor(seconds / 60)}分${seconds % 60}秒`
  return `${Math.floor(seconds / 3600)}小时${Math.floor((seconds % 3600) / 60)}分`
})

const progressStatus = computed(() => {
  if (uploadStatus.value === 'success') return 'success'
  if (uploadStatus.value === 'error') return 'exception'
  return undefined
})

const progressText = computed(() => {
  if (uploadStatus.value === 'idle') return '等待上传'
  if (uploadStatus.value === 'uploading') {
    return `${uploadProgress.value}% | ${formatSize(uploadSpeed.value)}/s | 剩余 ${remainingTime.value}`
  }
  if (uploadStatus.value === 'success') return '上传完成'
  if (uploadStatus.value === 'error') return '上传失败'
  return ''
})

// 监听对话框关闭，重置状态
watch(visible, (newVal) => {
  if (!newVal) {
    resetState()
  }
})

function resetState() {
  fileList.value = []
  uploadProgress.value = 0
  uploadStatus.value = 'idle'
  uploadSpeed.value = 0
  uploadedSize.value = 0
  errorMessage.value = ''
  uploadedFiles.value = []
}

function formatSize(size: number): string {
  if (size < 1024) return `${size} B`
  if (size < 1024 * 1024) return `${(size / 1024).toFixed(2)} KB`
  if (size < 1024 * 1024 * 1024) return `${(size / 1024 / 1024).toFixed(2)} MB`
  return `${(size / 1024 / 1024 / 1024).toFixed(2)} GB`
}

// 方法
function handleDragOver(e: DragEvent) {
  e.preventDefault()
  isDragging.value = true
}

function handleDragLeave(e: DragEvent) {
  e.preventDefault()
  isDragging.value = false
}

function handleDrop(e: DragEvent) {
  e.preventDefault()
  isDragging.value = false
  
  if (uploadStatus.value === 'uploading') return
  
  const files = e.dataTransfer?.files
  if (files) {
    addFiles(Array.from(files))
  }
}

function handleFileSelect(e: Event) {
  if (uploadStatus.value === 'uploading') return
  
  const target = e.target as HTMLInputElement
  const files = target.files
  if (files) {
    addFiles(Array.from(files))
  }
  // 重置 input 以允许选择相同文件
  target.value = ''
}

function addFiles(files: File[]) {
  // 验证文件名
  const invalidChars = ['/', '\\', ':', '*', '?', '"', '<', '>', '|']
  
  for (const file of files) {
    const name = file.name
    for (const char of invalidChars) {
      if (name.includes(char)) {
        ElMessage.warning(`文件名包含非法字符: ${name}`)
        return
      }
    }
    
    // 检查是否已存在
    if (fileList.value.some(f => f.name === name)) {
      ElMessage.warning(`文件已存在: ${name}`)
      return
    }
  }
  
  fileList.value.push(...files)
}

function removeFile(index: number) {
  if (uploadStatus.value === 'uploading') return
  fileList.value.splice(index, 1)
}

// 节流更新进度，避免频繁更新导致性能问题
function throttleProgressUpdate(percent: number) {
  const now = Date.now()
  const currentBytes = (percent / 100) * totalSize.value
  
  // 每 200ms 更新一次 UI
  if (now - lastUpdateTime >= 200) {
    // 计算上传速度
    const timeDiff = (now - lastUpdateTime) / 1000
    const bytesDiff = currentBytes - lastUploadedBytes
    uploadSpeed.value = bytesDiff / timeDiff
    
    lastUploadedBytes = currentBytes
    lastUpdateTime = now
  }
  
  uploadedSize.value = currentBytes
  uploadProgress.value = percent
}

async function handleUpload() {
  if (fileList.value.length === 0) {
    ElMessage.warning('请选择要上传的文件')
    return
  }
  
  uploadStatus.value = 'uploading'
  uploadProgress.value = 0
  uploadSpeed.value = 0
  uploadedSize.value = 0
  errorMessage.value = ''
  
  // 初始化时间追踪
  uploadStartTime = Date.now()
  lastUpdateTime = uploadStartTime
  lastUploadedBytes = 0
  
  try {
    const response = await uploadFiles(
      fileList.value,
      props.currentPath,
      throttleProgressUpdate
    )
    
    if (response.success && response.data) {
      uploadStatus.value = 'success'
      uploadProgress.value = 100
      uploadedFiles.value = response.data
      emit('upload-success', response.data)
      ElMessage.success(`成功上传 ${response.data.length} 个文件`)
    } else {
      uploadStatus.value = 'error'
      errorMessage.value = response.error || '上传失败'
      ElMessage.error(errorMessage.value)
    }
  } catch (error) {
    uploadStatus.value = 'error'
    errorMessage.value = '网络错误，上传失败'
    ElMessage.error(errorMessage.value)
  }
}

function handleClose() {
  if (uploadStatus.value === 'uploading') {
    ElMessage.warning('正在上传中，请等待完成')
    return
  }
  resetState()
  visible.value = false
}

function handleRetry() {
  uploadStatus.value = 'idle'
  uploadProgress.value = 0
  errorMessage.value = ''
}
</script>

<template>
  <el-dialog
    v-model="visible"
    title="上传文件"
    width="600px"
    :close-on-click-modal="uploadStatus !== 'uploading'"
    :close-on-press-escape="uploadStatus !== 'uploading'"
    :show-close="uploadStatus !== 'uploading'"
    @close="handleClose"
  >
    <!-- 拖拽上传区域 -->
    <div 
      v-if="uploadStatus === 'idle'"
      class="upload-area"
      :class="{ dragging: isDragging }"
      @dragover="handleDragOver"
      @dragleave="handleDragLeave"
      @drop="handleDrop"
    >
      <el-icon :size="48" color="#4A90D9"><Upload /></el-icon>
      <p class="upload-text">拖拽文件到此处上传</p>
      <p class="upload-tip">或点击下方按钮选择文件</p>
      
      <input 
        type="file"
        multiple
        ref="fileInput"
        @change="handleFileSelect"
        style="display: none"
      />
      
      <el-button type="primary" @click="($refs.fileInput as HTMLInputElement).click()">
        选择文件
      </el-button>
    </div>

    <!-- 上传进度区域 -->
    <div v-else class="upload-progress-area">
      <!-- 进度条 -->
      <div class="progress-container">
        <el-progress 
          :percentage="uploadProgress" 
          :status="progressStatus"
          :stroke-width="20"
          :text-inside="true"
        />
        <div class="progress-info">
          <span class="progress-text">{{ progressText }}</span>
          <span class="size-info">
            {{ formatSize(uploadedSize) }} / {{ formatSize(totalSize) }}
          </span>
        </div>
      </div>
      
      <!-- 状态图标 -->
      <div v-if="uploadStatus !== 'uploading'" class="status-icon">
        <el-icon v-if="uploadStatus === 'success'" :size="64" color="#67C23A">
          <CircleCheck />
        </el-icon>
        <el-icon v-else-if="uploadStatus === 'error'" :size="64" color="#F56C6C">
          <CircleClose />
        </el-icon>
      </div>
      
      <!-- 成功信息 -->
      <div v-if="uploadStatus === 'success'" class="success-info">
        <p>成功上传 {{ uploadedFiles.length }} 个文件</p>
      </div>
      
      <!-- 错误信息 -->
      <div v-if="uploadStatus === 'error'" class="error-info">
        <p>{{ errorMessage }}</p>
      </div>
    </div>

    <!-- 文件列表 -->
    <div v-if="fileList.length > 0 && uploadStatus === 'idle'" class="file-list-preview">
      <div class="list-header">
        <span>已选择 {{ fileList.length }} 个文件</span>
        <span>总大小: {{ formatSize(totalSize) }}</span>
      </div>
      
      <div class="file-items">
        <div v-for="(file, index) in fileList" :key="file.name" class="file-item">
          <el-icon :size="20"><Document /></el-icon>
          <span class="file-name">{{ file.name }}</span>
          <span class="file-size">{{ formatSize(file.size) }}</span>
          <el-button 
            size="small"
            type="danger"
            circle
            @click="removeFile(index)"
          >
            ×
          </el-button>
        </div>
      </div>
    </div>

    <template #footer>
      <el-button 
        v-if="uploadStatus === 'error'"
        type="primary"
        @click="handleRetry"
      >
        重新上传
      </el-button>
      <el-button 
        v-if="uploadStatus !== 'uploading'"
        @click="handleClose"
      >
        {{ uploadStatus === 'success' ? '完成' : '取消' }}
      </el-button>
      <el-button 
        v-if="uploadStatus === 'idle'"
        type="primary"
        :disabled="fileList.length === 0"
        @click="handleUpload"
      >
        开始上传
      </el-button>
      <el-button 
        v-if="uploadStatus === 'uploading'"
        type="info"
        disabled
      >
        <el-icon class="is-loading"><Loading /></el-icon>
        上传中...
      </el-button>
    </template>
  </el-dialog>
</template>

<style scoped>
.upload-area {
  border: 2px dashed #e4e7ed;
  border-radius: 8px;
  padding: 40px;
  text-align: center;
  transition: all 0.3s ease;
  
  &.dragging {
    border-color: #4A90D9;
    background: #f0f7ff;
  }
}

.upload-text {
  font-size: 16px;
  color: #333;
  margin: 16px 0 8px;
}

.upload-tip {
  font-size: 14px;
  color: #999;
  margin-bottom: 16px;
}

.upload-progress-area {
  padding: 20px;
  text-align: center;
}

.progress-container {
  margin-bottom: 20px;
}

.progress-info {
  display: flex;
  justify-content: space-between;
  margin-top: 12px;
  font-size: 13px;
  color: #666;
}

.progress-text {
  color: #409EFF;
  font-weight: 500;
}

.size-info {
  color: #999;
}

.status-icon {
  margin: 20px 0;
}

.success-info {
  color: #67C23A;
  font-size: 14px;
  margin-top: 10px;
}

.error-info {
  color: #F56C6C;
  font-size: 14px;
  margin-top: 10px;
}

.file-list-preview {
  margin-top: 20px;
  border-top: 1px solid #eee;
  padding-top: 16px;
}

.list-header {
  display: flex;
  justify-content: space-between;
  color: #666;
  font-size: 14px;
  margin-bottom: 12px;
}

.file-items {
  max-height: 200px;
  overflow-y: auto;
}

.file-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 8px;
  border-radius: 4px;
  background: #f5f7fa;
  margin-bottom: 8px;
}

.file-name {
  flex: 1;
  font-weight: 500;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.file-size {
  color: #999;
  font-size: 12px;
  flex-shrink: 0;
}

/* 手机端响应式 */
@media (max-width: 768px) {
  .upload-area {
    padding: 20px 12px;
  }
  
  .upload-text {
    font-size: 14px;
    margin: 12px 0 6px;
  }
  
  .upload-tip {
    font-size: 12px;
    margin-bottom: 12px;
  }
  
  .file-item {
    flex-wrap: wrap;
    gap: 8px;
    padding: 6px;
  }
  
  .file-size {
    font-size: 11px;
  }
  
  .progress-info {
    flex-direction: column;
    gap: 4px;
    text-align: center;
  }
}
</style>