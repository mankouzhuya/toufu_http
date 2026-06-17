<script setup lang="ts">
import { computed } from 'vue'
import { Folder, Document, MoreFilled } from '@element-plus/icons-vue'
import type { FileItem } from '@/types'

// Props
const props = defineProps<{
  files: FileItem[]
  loading: boolean
  selected: FileItem[]
}>()

// Emits
const emit = defineEmits<{
  select: [file: FileItem]
  open: [path: string]
  rename: [file: FileItem]
  delete: [file: FileItem]
  download: [file: FileItem]
  preview: [file: FileItem]
}>()

// 方法
function isSelected(file: FileItem): boolean {
  return props.selected.some(f => f.path === file.path)
}

function handleSelect(file: FileItem) {
  emit('select', file)
}

function handleOpen(file: FileItem) {
  if (file.is_dir) {
    emit('open', file.path)
  } else {
    emit('preview', file)
  }
}

function handleDoubleClick(file: FileItem) {
  handleOpen(file)
}

function formatSize(size: number): string {
  if (size < 1024) return `${size} B`
  if (size < 1024 * 1024) return `${(size / 1024).toFixed(2)} KB`
  if (size < 1024 * 1024 * 1024) return `${(size / 1024 / 1024).toFixed(2)} MB`
  return `${(size / 1024 / 1024 / 1024).toFixed(2)} GB`
}

function formatDate(dateStr: string): string {
  return new Date(dateStr).toLocaleString()
}

function getFileIcon(file: FileItem) {
  return file.is_dir ? Folder : Document
}

function getIconColor(file: FileItem): string {
  if (file.is_dir) return '#E6A23C'
  
  const ext = file.extension?.toLowerCase()
  if (['jpg', 'jpeg', 'png', 'gif', 'bmp', 'svg'].includes(ext || '')) return '#67C23A'
  if (['pdf'].includes(ext || '')) return '#F56C6C'
  if (['doc', 'docx', 'xls', 'xlsx', 'ppt', 'pptx'].includes(ext || '')) return '#409EFF'
  if (['zip', 'rar', '7z', 'tar', 'gz'].includes(ext || '')) return '#909399'
  if (['mp3', 'wav', 'flac', 'mp4', 'avi', 'mkv'].includes(ext || '')) return '#E6A23C'
  
  return '#909399'
}
</script>

<template>
  <div class="file-list">
    <!-- 加载状态 -->
    <div v-if="loading" class="loading-skeleton">
      <el-skeleton :rows="5" animated />
    </div>

    <!-- 空状态 -->
    <div v-else-if="files.length === 0" class="empty-state">
      <el-empty description="当前目录为空" />
    </div>

    <!-- 文件列表 -->
    <el-table 
      v-else
      :data="files"
      style="width: 100%"
      @row-dblclick="handleDoubleClick"
    >
      <el-table-column width="50">
        <template #default="{ row }">
          <el-checkbox 
            :model-value="isSelected(row)"
            @change="handleSelect(row)"
          />
        </template>
      </el-table-column>

      <el-table-column label="名称" min-width="200">
        <template #default="{ row }">
          <div class="file-name-cell">
            <el-icon :size="24" :color="getIconColor(row)">
              <component :is="getFileIcon(row)" />
            </el-icon>
            <span class="file-name">{{ row.name }}</span>
          </div>
        </template>
      </el-table-column>

      <el-table-column label="大小" width="120">
        <template #default="{ row }">
          <span v-if="row.is_dir">-</span>
          <span v-else>{{ formatSize(row.size) }}</span>
        </template>
      </el-table-column>

      <el-table-column label="修改时间" width="180">
        <template #default="{ row }">
          {{ formatDate(row.modified) }}
        </template>
      </el-table-column>

      <el-table-column label="操作" width="150" fixed="right">
        <template #default="{ row }">
          <el-dropdown trigger="click">
            <el-button size="small" :icon="MoreFilled" circle />
            <template #dropdown>
              <el-dropdown-menu>
                <el-dropdown-item 
                  v-if="!row.is_dir"
                  @click="emit('preview', row)"
                >
                  预览
                </el-dropdown-item>
                <el-dropdown-item 
                  v-if="!row.is_dir"
                  @click="emit('download', row)"
                >
                  下载
                </el-dropdown-item>
                <el-dropdown-item @click="emit('rename', row)">
                  重命名
                </el-dropdown-item>
                <el-dropdown-item @click="emit('delete', row)">
                  删除
                </el-dropdown-item>
              </el-dropdown-menu>
            </template>
          </el-dropdown>
        </template>
      </el-table-column>
    </el-table>
  </div>
</template>

<style scoped>
.file-list {
  background: var(--bg-card);
  border-radius: var(--radius-md);
  padding: var(--spacing-md);
  box-shadow: var(--shadow-base);
  border: 1px solid var(--border-lighter);
  transition: box-shadow var(--transition-base);
}

.file-list:hover {
  box-shadow: var(--shadow-light);
}

.loading-skeleton {
  padding: var(--spacing-lg);
}

.empty-state {
  padding: var(--spacing-xl);
}

.file-name-cell {
  display: flex;
  align-items: center;
  gap: var(--spacing-md);
}

.file-name {
  font-weight: 500;
  color: var(--text-primary);
  transition: color var(--transition-base);
}

.file-name:hover {
  color: var(--primary-color);
}

.el-table {
  --el-table-header-bg-color: var(--bg-page);
  --el-table-row-hover-bg-color: var(--bg-hover);
  --el-table-border-color: var(--border-lighter);
  --el-table-text-color: var(--text-regular);
  --el-table-header-text-color: var(--text-primary);
}

.el-table__row {
  cursor: pointer;
  transition: all var(--transition-base);
}

.el-table__row:hover .file-name {
  color: var(--primary-color);
}

.el-dropdown-menu {
  border-radius: var(--radius-md);
  border: 1px solid var(--border-lighter);
  box-shadow: var(--shadow-light);
}

.el-dropdown-menu__item {
  padding: var(--spacing-sm) var(--spacing-md);
  transition: all var(--transition-base);
}

.el-dropdown-menu__item:hover {
  background: var(--primary-light);
  color: var(--primary-color);
}

.el-button.is-circle {
  transition: all var(--transition-base);
}

.el-button.is-circle:hover {
  transform: scale(1.1);
  background: var(--primary-light);
  color: var(--primary-color);
}

/* 操作列居中 */
.el-table .el-table__cell:last-child {
  text-align: center;
}

.el-table .el-table__cell:last-child .el-dropdown {
  display: inline-flex;
  justify-content: center;
  align-items: center;
}

@media (max-width: 768px) {
  .file-list {
    padding: var(--spacing-sm);
    border-radius: var(--radius-sm);
  }
  
  .el-table {
    font-size: var(--font-sm);
  }
  
  .file-name-cell {
    gap: var(--spacing-sm);
  }
  
  .file-name {
    font-size: var(--font-sm);
  }
  
  /* 手机端隐藏部分列 */
  .el-table .el-table__cell:nth-child(3),
  .el-table .el-table__cell:nth-child(4) {
    display: none;
  }
}

@media (max-width: 480px) {
  .file-list {
    padding: var(--spacing-xs);
  }
  
  .el-table {
    font-size: var(--font-xs);
  }
  
  .file-name-cell .el-icon {
    font-size: 18px;
  }
}
</style>