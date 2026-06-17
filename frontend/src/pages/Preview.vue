<script setup lang="ts">
import { ref, onMounted, computed } from 'vue'
import { useRoute } from 'vue-router'
import { ElMessage } from 'element-plus'
import { Download, ArrowLeft } from '@element-plus/icons-vue'
import { previewFile, downloadFile } from '@/api'

const route = useRoute()

// 状态
const filePath = ref('')
const fileContent = ref('')
const fileType = ref('')
const loading = ref(false)
const error = ref('')
const isImage = computed(() => 
  fileType.value.startsWith('image/')
)
const isText = computed(() => 
  fileType.value.startsWith('text/') || 
  fileType.value.includes('json') ||
  fileType.value.includes('javascript') ||
  fileType.value.includes('xml')
)
const isPDF = computed(() => 
  fileType.value === 'application/pdf'
)

// 初始化
onMounted(() => {
  filePath.value = route.query.path as string || ''
  if (filePath.value) {
    loadPreview()
  }
})

// 方法
async function loadPreview() {
  loading.value = true
  error.value = ''
  
  try {
    const url = previewFile(filePath.value)
    const response = await fetch(url)
    
    if (!response.ok) {
      throw new Error('加载失败')
    }
    
    fileType.value = response.headers.get('content-type') || ''
    
    if (isText.value) {
      fileContent.value = await response.text()
    } else if (isImage.value) {
      fileContent.value = url
    } else if (isPDF.value) {
      fileContent.value = url
    } else {
      error.value = '此文件类型不支持预览'
    }
  } catch (e) {
    error.value = '加载文件失败'
    ElMessage.error('加载文件失败')
  } finally {
    loading.value = false
  }
}

function handleDownload() {
  const url = downloadFile(filePath.value)
  window.open(url, '_blank')
}

function goBack() {
  window.history.back()
}

function getFileName(): string {
  const parts = filePath.value.split('/')
  return parts[parts.length - 1] || filePath.value
}
</script>

<template>
  <div class="preview-page">
    <!-- 工具栏 -->
    <div class="toolbar">
      <el-button :icon="ArrowLeft" @click="goBack">返回</el-button>
      <span class="file-name">{{ getFileName() }}</span>
      <el-button type="primary" :icon="Download" @click="handleDownload">
        下载
      </el-button>
    </div>

    <!-- 内容区域 -->
    <div class="content-container">
      <div v-if="loading" class="loading">
        <el-icon class="is-loading" :size="32"><ArrowLeft /></el-icon>
        <span>加载中...</span>
      </div>

      <div v-else-if="error" class="error">
        <el-empty :description="error">
          <el-button type="primary" @click="handleDownload">下载文件</el-button>
        </el-empty>
      </div>

      <div v-else-if="isImage" class="image-preview">
        <img :src="fileContent" :alt="getFileName()" />
      </div>

      <div v-else-if="isText" class="text-preview">
        <pre>{{ fileContent }}</pre>
      </div>

      <div v-else-if="isPDF" class="pdf-preview">
        <iframe :src="fileContent" width="100%" height="100%"></iframe>
      </div>

      <div v-else class="unsupported">
        <el-empty description="此文件类型不支持预览">
          <el-button type="primary" @click="handleDownload">下载文件</el-button>
        </el-empty>
      </div>
    </div>
  </div>
</template>

<style scoped>
.preview-page {
  min-height: 100vh;
  background: #f5f7fa;
}

.toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 16px 20px;
  background: white;
  box-shadow: 0 2px 4px rgba(0, 0, 0, 0.1);
  position: sticky;
  top: 0;
  z-index: 100;
}

.file-name {
  font-size: 16px;
  font-weight: 500;
  flex: 1;
  margin: 0 16px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.content-container {
  padding: 20px;
  min-height: calc(100vh - 60px);
}

.loading {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  height: 400px;
}

.error, .unsupported {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 400px;
}

.image-preview {
  display: flex;
  align-items: center;
  justify-content: center;
  background: white;
  border-radius: 8px;
  padding: 20px;
  
  img {
    max-width: 100%;
    max-height: calc(100vh - 100px);
    object-fit: contain;
  }
}

.text-preview {
  background: white;
  border-radius: 8px;
  padding: 20px;
  
  pre {
    white-space: pre-wrap;
    word-wrap: break-word;
    font-family: 'Courier New', monospace;
    font-size: 14px;
    line-height: 1.6;
    margin: 0;
  }
}

.pdf-preview {
  background: white;
  border-radius: 8px;
  height: calc(100vh - 100px);
  
  iframe {
    border: none;
    border-radius: 8px;
  }
}

/* 手机端响应式 */
@media (max-width: 768px) {
  .toolbar {
    padding: 12px;
    gap: 8px;
    position: sticky;
    top: 0;
    z-index: 100;
  }
  
  .toolbar .el-button {
    padding: 8px 16px;
    flex-shrink: 0;
  }
  
  .file-name {
    margin: 0 8px;
    font-size: 14px;
    text-align: center;
  }
  
  .content-container {
    padding: 12px;
  }
  
  .image-preview {
    padding: 12px;
  }
  
  .image-preview img {
    max-height: calc(100vh - 120px);
  }
  
  .text-preview {
    padding: 12px;
  }
  
  .text-preview pre {
    font-size: 13px;
  }
  
  .pdf-preview {
    height: calc(100vh - 80px);
  }
}

@media (max-width: 480px) {
  .toolbar {
    padding: 8px;
    flex-wrap: nowrap;
  }
  
  .file-name {
    margin: 0 4px;
    font-size: 13px;
  }
  
  .toolbar .el-button {
    padding: 6px 12px;
    font-size: 12px;
  }
}
</style>