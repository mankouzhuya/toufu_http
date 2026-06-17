<script setup lang="ts">
import { Folder, ArrowUp } from '@element-plus/icons-vue'

interface BreadcrumbItem {
  title: string
  path: string
}

// Props
const props = defineProps<{
  items: BreadcrumbItem[]
}>()

// Emits
const emit = defineEmits<{
  change: [path: string]
}>()

// 方法
function handleClick(item: BreadcrumbItem) {
  emit('change', item.path)
}

// 返回上一层
function goUpOneLevel() {
  const items = props.items
  if (items.length > 1) {
    emit('change', items[items.length - 2].path)
  } else {
    emit('change', '')
  }
}
</script>

<template>
  <div class="breadcrumb-nav">
    <!-- 面包屑路径 -->
    <div class="breadcrumb-list">
      <template v-for="(item, index) in props.items" :key="item.path">
        <a 
          class="breadcrumb-link"
          :class="{ current: index === props.items.length - 1 }"
          @click.prevent="handleClick(item)"
        >
          <el-icon v-if="index === 0"><Folder /></el-icon>
          {{ item.title }}
        </a>
        <span v-if="index < props.items.length - 1" class="separator">/</span>
      </template>
    </div>
    
    <!-- 返回上一层 -->
    <a 
      v-if="props.items.length > 1"
      class="breadcrumb-link breadcrumb-up"
      @click.prevent="goUpOneLevel"
    >
      <el-icon><ArrowUp /></el-icon>
      返回上一层
    </a>
  </div>
</template>

<style scoped>
.breadcrumb-nav {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--spacing-sm);
  padding: var(--spacing-sm) var(--spacing-md);
  background: var(--bg-page);
  border-radius: var(--radius-md);
  margin-bottom: var(--spacing-md);
  border: 1px solid var(--border-lighter);
  transition: all var(--transition-base);
}

.breadcrumb-nav:hover {
  box-shadow: var(--shadow-base);
}

.breadcrumb-link {
  display: inline-flex;
  align-items: center;
  gap: var(--spacing-xs);
  color: var(--primary-color);
  text-decoration: none;
  cursor: pointer;
  transition: all var(--transition-base);
  white-space: nowrap;
  padding: var(--spacing-xs) var(--spacing-sm);
  border-radius: var(--radius-sm);
}

.breadcrumb-link:hover {
  color: var(--primary-hover);
  background: var(--primary-light);
  text-decoration: none;
}

.breadcrumb-link.current {
  color: var(--text-primary);
  font-weight: 500;
  cursor: default;
  background: transparent;
}

.breadcrumb-up {
  font-weight: 500;
  background: var(--bg-card);
  border: 1px solid var(--border-light);
  padding: var(--spacing-xs) var(--spacing-md);
}

.breadcrumb-up:hover {
  background: var(--primary-light);
  border-color: var(--primary-color);
}

.separator {
  color: var(--text-placeholder);
  font-size: var(--font-sm);
  user-select: none;
}

.breadcrumb-list {
  display: flex;
  align-items: center;
  gap: var(--spacing-xs);
  flex-wrap: wrap;
}

@media (max-width: 768px) {
  .breadcrumb-nav {
    padding: var(--spacing-xs) var(--spacing-sm);
    font-size: var(--font-sm);
    flex-direction: row;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--spacing-sm);
  }
  
  .breadcrumb-list {
    flex: 1;
    min-width: 0;
    overflow: hidden;
  }
  
  .breadcrumb-link {
    padding: 4px 6px;
    font-size: 13px;
  }
  
  .breadcrumb-up {
    margin-left: 8px;
    padding: 6px 12px;
    font-size: 13px;
    flex-shrink: 0;
    white-space: nowrap;
  }
}

@media (max-width: 480px) {
  .breadcrumb-nav {
    flex-direction: row;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--spacing-xs);
    padding: 8px;
  }
  
  .breadcrumb-list {
    flex: 1;
    min-width: 0;
  }
  
  .breadcrumb-up {
    margin-left: 0;
    flex-shrink: 0;
    white-space: nowrap;
  }
}
</style>