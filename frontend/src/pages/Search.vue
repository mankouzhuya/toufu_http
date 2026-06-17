<script setup lang="ts">
import { ref, onMounted, computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
import { Search, Folder, Document, HomeFilled } from '@element-plus/icons-vue'
import { searchFiles, downloadFile } from '@/api'
import type { FileItem, SearchRequest, SearchResult } from '@/types'

const route = useRoute()
const router = useRouter()

// 状态
const query = ref('')
const searchType = ref<'all' | 'file' | 'folder'>('all')
const recursive = ref(true)
const searchPath = ref('')
const results = ref<FileItem[]>([])
const loading = ref(false)
const total = ref(0)

// 初始化
onMounted(() => {
  const q = route.query.query as string
  if (q) {
    query.value = q
    handleSearch()
  }
})

// 方法
async function handleSearch() {
  if (!query.value.trim()) {
    ElMessage.warning('请输入搜索关键词')
    return
  }

  loading.value = true
  try {
    const request: SearchRequest = {
      query: query.value.trim(),
      path: searchPath.value || undefined,
      search_type: searchType.value,
      recursive: recursive.value,
    }
    const response = await searchFiles(request)
    if (response.success && response.data) {
      results.value = response.data.items
      total.value = response.data.total
    } else {
      ElMessage.error(response.error || '搜索失败')
    }
  } catch (error) {
    ElMessage.error('搜索失败')
  } finally {
    loading.value = false
  }
}

function handleOpen(item: FileItem) {
  if (item.is_dir) {
    router.push(`/?path=${encodeURIComponent(item.path)}`)
  } else {
    window.open(`/preview?path=${encodeURIComponent(item.path)}`, '_blank')
  }
}

function handleDownload(item: FileItem) {
  if (!item.is_dir) {
    const url = downloadFile(item.path)
    window.open(url, '_blank')
  }
}

// 高亮关键词
function highlightKeyword(text: string): string {
  if (!query.value) return text
  const regex = new RegExp(query.value, 'gi')
  return text.replace(regex, `<span class="highlight">${query.value}</span>`)
}

// 格式化文件大小
function formatSize(size: number): string {
  if (size < 1024) return `${size} B`
  if (size < 1024 * 1024) return `${(size / 1024).toFixed(2)} KB`
  if (size < 1024 * 1024 * 1024) return `${(size / 1024 / 1024).toFixed(2)} MB`
  return `${(size / 1024 / 1024 / 1024).toFixed(2)} GB`
}
</script>

<template>
  <div class="search-page">
    <!-- 导航栏 -->
    <div class="nav-bar">
      <el-button type="primary" @click="router.push('/')">
        <el-icon><HomeFilled /></el-icon>
        返回首页
      </el-button>
    </div>
    
    <!-- 搜索栏 -->
    <div class="search-bar">
      <div class="search-input-row">
        <el-input
          v-model="query"
          placeholder="输入关键词搜索..."
          size="large"
          :prefix-icon="Search"
          @keyup.enter="handleSearch"
          class="search-input"
        />
        <el-button 
          type="primary" 
          size="large" 
          class="search-btn"
          @click="handleSearch" 
          :loading="loading"
        >
          <el-icon class="search-icon"><Search /></el-icon>
          <span class="search-text">搜索</span>
        </el-button>
      </div>
      
      <div class="search-options">
        <el-select v-model="searchType" placeholder="类型" style="width: 120px">
          <el-option label="全部" value="all" />
          <el-option label="文件" value="file" />
          <el-option label="文件夹" value="folder" />
        </el-select>
        
        <el-checkbox v-model="recursive">递归搜索</el-checkbox>
        
        <el-input
          v-model="searchPath"
          placeholder="指定搜索路径（可选）"
          style="width: 200px"
        />
      </div>
    </div>

    <!-- 搜索结果 -->
    <div class="results-container">
      <div v-if="loading" class="loading">
        <el-icon class="is-loading"><Search /></el-icon>
        <span>搜索中...</span>
      </div>

      <div v-else-if="results.length === 0 && query" class="empty">
        <el-empty description="未找到匹配的文件" />
      </div>

      <div v-else-if="results.length > 0" class="results">
        <div class="results-header">
          <span>找到 {{ total }} 个结果</span>
        </div>
        
        <div class="results-list">
          <div 
            v-for="item in results" 
            :key="item.path"
            class="result-item"
            @click="handleOpen(item)"
          >
            <div class="item-icon">
              <el-icon :size="32">
                <Folder v-if="item.is_dir" />
                <Document v-else />
              </el-icon>
            </div>
            
            <div class="item-info">
              <div class="item-name" v-html="highlightKeyword(item.name)"></div>
              <div class="item-path">{{ item.path }}</div>
              <div class="item-meta">
                <span v-if="!item.is_dir">{{ formatSize(item.size) }}</span>
                <span>{{ new Date(item.modified).toLocaleString() }}</span>
              </div>
            </div>
            
            <div class="item-actions">
              <el-button 
                v-if="!item.is_dir"
                size="small"
                @click.stop="handleDownload(item)"
              >
                下载
              </el-button>
            </div>
          </div>
        </div>
      </div>

      <div v-else class="initial">
        <el-empty description="输入关键词开始搜索" />
      </div>
    </div>
  </div>
</template>

<style scoped>
.search-page {
  padding: var(--spacing-lg);
  max-width: 1000px;
  margin: 0 auto;
}

.nav-bar {
  margin-bottom: var(--spacing-md);
}

.nav-bar .el-button {
  border-radius: var(--radius-md);
  font-weight: 500;
  transition: all var(--transition-base);
}

.nav-bar .el-button:hover {
  transform: translateY(-1px);
  box-shadow: 0 4px 12px rgba(64, 158, 255, 0.3);
}

.search-bar {
  background: var(--bg-card);
  padding: var(--spacing-lg);
  border-radius: var(--radius-md);
  margin-bottom: var(--spacing-lg);
  box-shadow: var(--shadow-base);
  border: 1px solid var(--border-lighter);
  transition: box-shadow var(--transition-base);
}

.search-bar:hover {
  box-shadow: var(--shadow-light);
}

.search-input-row {
  display: flex;
  gap: var(--spacing-md);
  align-items: center;
}

.search-input {
  flex: 1;
}

.search-btn {
  padding: 12px 28px;
  font-size: var(--font-md);
  font-weight: 500;
  border-radius: var(--radius-md);
  display: flex;
  align-items: center;
  gap: var(--spacing-sm);
  transition: all var(--transition-base);
}

.search-btn .search-icon {
  font-size: var(--font-lg);
}

.search-btn:hover {
  transform: translateY(-2px);
  box-shadow: 0 6px 16px rgba(64, 158, 255, 0.4);
}

.search-options {
  display: flex;
  gap: var(--spacing-md);
  margin-top: var(--spacing-md);
  align-items: center;
}

.results-container {
  background: var(--bg-card);
  padding: var(--spacing-lg);
  border-radius: var(--radius-md);
  box-shadow: var(--shadow-base);
  border: 1px solid var(--border-lighter);
}

.loading {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: var(--spacing-sm);
  padding: var(--spacing-xl);
  color: var(--text-secondary);
}

.results-header {
  padding-bottom: var(--spacing-md);
  border-bottom: 1px solid var(--border-lighter);
  color: var(--text-secondary);
  font-size: var(--font-sm);
}

.results-list {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-md);
}

.result-item {
  display: flex;
  align-items: center;
  padding: var(--spacing-md);
  border-radius: var(--radius-md);
  cursor: pointer;
  transition: all var(--transition-base);
  border: 1px solid transparent;
}

.result-item:hover {
  background: var(--bg-hover);
  border-color: var(--border-lighter);
  transform: translateX(4px);
}

.item-icon {
  margin-right: var(--spacing-md);
  color: var(--primary-color);
}

.item-info {
  flex: 1;
}

.item-name {
  font-size: var(--font-md);
  font-weight: 500;
  margin-bottom: var(--spacing-xs);
  color: var(--text-primary);
}

.item-name .highlight {
  color: var(--primary-color);
  background: var(--primary-light);
  padding: 2px 6px;
  border-radius: var(--radius-sm);
  font-weight: 600;
}

.item-path {
  font-size: var(--font-xs);
  color: var(--text-secondary);
  margin-bottom: var(--spacing-xs);
}

.item-meta {
  font-size: var(--font-xs);
  color: var(--text-regular);
  display: flex;
  gap: var(--spacing-md);
}

.item-actions {
  margin-left: var(--spacing-md);
}

.item-actions .el-button {
  border-radius: var(--radius-md);
  transition: all var(--transition-base);
}

.item-actions .el-button:hover {
  transform: translateY(-1px);
}

@media (max-width: 768px) {
  .search-page {
    padding: var(--spacing-sm);
  }
  
  .search-bar {
    padding: var(--spacing-md);
  }
  
  .search-input-row {
    flex-direction: column;
    gap: var(--spacing-sm);
  }
  
  .search-input {
    width: 100%;
  }
  
  .search-btn {
    width: 100%;
    justify-content: center;
  }
  
  .search-options {
    flex-direction: column;
    gap: var(--spacing-sm);
    width: 100%;
  }
  
  .search-options .el-select,
  .search-options .el-input {
    width: 100% !important;
  }
  
  .result-item {
    flex-direction: column;
    align-items: flex-start;
    padding: var(--spacing-sm);
  }
  
  .item-icon {
    margin-right: var(--spacing-sm);
    margin-bottom: var(--spacing-xs);
  }
  
  .item-actions {
    margin-left: 0;
    margin-top: var(--spacing-sm);
    width: 100%;
  }
  
  .item-actions .el-button {
    width: 100%;
  }
}

@media (max-width: 480px) {
  .nav-bar .el-button {
    width: 100%;
  }
}
</style>