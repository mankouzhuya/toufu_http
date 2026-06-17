<script setup lang="ts">
import { RouterView } from 'vue-router'
import { useThemeStore } from '@/stores/themeStore'

const themeStore = useThemeStore()
</script>

<template>
  <el-config-provider>
    <RouterView />
  </el-config-provider>
</template>

<style>
#app {
  width: 100%;
  min-height: 100vh;
  background-color: var(--bg-page);
}

/* 手机端对话框响应式 */
@media (max-width: 768px) {
  .el-dialog__wrapper {
    padding: 0 !important;
  }
  
  /* 非全屏对话框 */
  .el-dialog:not(.is-fullscreen) {
    width: 95% !important;
    max-width: 95vw !important;
    margin: 15vh auto !important;
  }
  
  .el-dialog:not(.is-fullscreen) .el-dialog__header {
    padding: 12px 16px !important;
  }
  
  .el-dialog:not(.is-fullscreen) .el-dialog__body {
    padding: 12px 16px !important;
  }
  
  .el-dialog:not(.is-fullscreen) .el-dialog__footer {
    padding: 8px 16px !important;
  }
}

/* 手机端按钮图标居中修复 */
@media (max-width: 768px) {
  /* 按钮整体居中 */
  .file-manager .toolbar-actions .el-button {
    display: flex !important;
    flex-direction: row !important;
    align-items: center !important;
    justify-content: center !important;
    text-align: center !important;
  }
  
  /* 覆盖Element Plus内部结构 */
  .file-manager .toolbar-actions .el-button .el-button__wrapper {
    display: flex !important;
    flex-direction: row !important;
    align-items: center !important;
    justify-content: center !important;
    width: 100% !important;
  }
  
  /* 按钮内容居中 */
  .file-manager .toolbar-actions .el-button .el-button__content {
    display: flex !important;
    flex-direction: row !important;
    align-items: center !important;
    justify-content: center !important;
    width: 100% !important;
  }
  
  /* 图标居中 */
  .file-manager .toolbar-actions .el-button .el-icon {
    display: flex !important;
    align-items: center !important;
    justify-content: center !important;
    margin-right: 4px !important;
    margin-left: 0 !important;
    flex-shrink: 0 !important;
  }
}

/* 文件列表操作列居中 - 全局样式 */
.el-table .el-table__cell:last-child .cell {
  display: flex;
  justify-content: center;
  align-items: center;
}

/* Element Plus 深色模式覆盖 */
.dark {
  color-scheme: dark;
}

.dark .el-card,
.dark .el-dialog,
.dark .el-message-box,
.dark .el-dropdown-menu,
.dark .el-select-dropdown,
.dark .el-popover {
  background-color: var(--bg-card);
  border-color: var(--border-base);
}

.dark .el-input__wrapper,
.dark .el-textarea__inner {
  background-color: var(--bg-card);
  box-shadow: 0 0 0 1px var(--border-base) inset;
}

.dark .el-input__inner {
  color: var(--text-primary);
}

.dark .el-button {
  background-color: var(--bg-card);
  border-color: var(--border-base);
  color: var(--text-primary);
}

.dark .el-button--primary {
  background-color: var(--primary-color);
  border-color: var(--primary-color);
  color: white;
}

.dark .el-button:hover {
  border-color: var(--primary-color);
  color: var(--primary-color);
}

.dark .el-button--primary:hover {
  background-color: var(--primary-hover);
}

.dark .el-checkbox__label {
  color: var(--text-primary);
}

.dark .el-select .el-input__wrapper {
  background-color: var(--bg-card);
}

.dark .el-select-dropdown__item {
  color: var(--text-primary);
}

.dark .el-select-dropdown__item:hover {
  background-color: var(--bg-hover);
}

.dark .el-table {
  background-color: var(--bg-card);
  --el-table-bg-color: var(--bg-card);
  --el-table-tr-bg-color: var(--bg-card);
  --el-table-header-bg-color: var(--bg-page);
  --el-table-row-hover-bg-color: var(--bg-hover);
  --el-table-border-color: var(--border-base);
  --el-table-text-color: var(--text-primary);
  --el-table-header-text-color: var(--text-primary);
}

.dark .el-table tr,
.dark .el-table td.el-table__cell,
.dark .el-table th.el-table__cell {
  background-color: var(--bg-card);
}

.dark .el-empty__description {
  color: var(--text-secondary);
}

.dark .el-dialog__title {
  color: var(--text-primary);
}

.dark .el-dialog__body {
  color: var(--text-primary);
}

/* 过渡动画 */
* {
  transition: background-color var(--transition-base), 
              border-color var(--transition-base),
              color var(--transition-base);
}
</style>