import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import type { FileItem, FileListResponse } from '@/types'
import { getFiles } from '@/api'

export const useFileStore = defineStore('file', () => {
  // 状态
  const currentPath = ref('')
  const files = ref<FileItem[]>([])
  const parentPath = ref<string | undefined>()
  const loading = ref(false)
  const selectedFiles = ref<FileItem[]>([])
  const uploadProgress = ref(0)
  const uploadFiles = ref<File[]>([])

  // 计算属性
  const totalFiles = computed(() => files.value.length)
  const hasSelection = computed(() => selectedFiles.value.length > 0)
  const breadcrumbItems = computed(() => {
    if (!currentPath.value) return [{ title: '根目录', path: '' }]
    
    // 统一使用 '/' 作为路径分隔符
    const normalizedPath = currentPath.value.replace(/\\/g, '/')
    const parts = normalizedPath.split('/')
    const items = [{ title: '根目录', path: '' }]
    
    parts.forEach((part, index) => {
      if (part) {
        items.push({
          title: part,
          path: parts.slice(0, index + 1).join('/'),
        })
      }
    })
    
    return items
  })

  // 方法
  async function loadFiles(path?: string) {
    loading.value = true
    try {
      const response = await getFiles(path)
      if (response.success && response.data) {
        files.value = response.data.items
        currentPath.value = response.data.current_path
        parentPath.value = response.data.parent_path
      }
    } catch (error) {
      console.error('Failed to load files:', error)
    } finally {
      loading.value = false
    }
  }

  function selectFile(file: FileItem) {
    const index = selectedFiles.value.findIndex(f => f.path === file.path)
    if (index > -1) {
      selectedFiles.value.splice(index, 1)
    } else {
      selectedFiles.value.push(file)
    }
  }

  function selectAll() {
    selectedFiles.value = [...files.value]
  }

  function clearSelection() {
    selectedFiles.value = []
  }

  function setUploadProgress(progress: number) {
    uploadProgress.value = progress
  }

  function addUploadFile(file: File) {
    uploadFiles.value.push(file)
  }

  function clearUploadFiles() {
    uploadFiles.value = []
    uploadProgress.value = 0
  }

  return {
    currentPath,
    files,
    parentPath,
    loading,
    selectedFiles,
    uploadProgress,
    uploadFiles,
    totalFiles,
    hasSelection,
    breadcrumbItems,
    loadFiles,
    selectFile,
    selectAll,
    clearSelection,
    setUploadProgress,
    addUploadFile,
    clearUploadFiles,
  }
})