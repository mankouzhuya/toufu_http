# 技术架构文档

## 1. 架构设计

```mermaid
flowchart TB
    subgraph "前端层"
        "Vue 3 应用"
        "Pinia 状态管理"
        "Vue Router"
        "Element Plus UI"
    end
    
    subgraph "后端层"
        "Rust + Axum"
        "文件服务"
        "搜索服务"
        "静态资源服务"
    end
    
    subgraph "数据层"
        "文件系统"
        "日志文件"
    end
    
    "Vue 3 应用" --> "Axum API"
    "Axum API" --> "文件服务"
    "Axum API" --> "搜索服务"
    "文件服务" --> "文件系统"
    "搜索服务" --> "文件系统"
    "静态资源服务" --> "rust-embed"
    "rust-embed" --> "前端静态资源"
```

## 2. 技术描述

### 2.1 前端技术栈
- **框架**: Vue 3 + Composition API
- **构建工具**: Vite 5
- **UI组件库**: Element Plus
- **状态管理**: Pinia
- **路由管理**: Vue Router 4
- **HTTP客户端**: Axios
- **样式**: SCSS + CSS Variables

### 2.2 后端技术栈
- **语言**: Rust (稳定版 ≥1.60.0)
- **Web框架**: Axum (≥0.6.0)
- **异步运行时**: Tokio
- **序列化**: Serde + Serde_json
- **日志**: Tracing + Tracing-subscriber
- **错误处理**: Anyhow + Thiserror
- **CLI**: Clap
- **静态资源嵌入**: Rust-embed
- **文件操作**: std::fs + walkdir
- **ZIP打包**: zip crate

### 2.3 打包方案
- 使用 rust-embed 将前端静态资源打包到后端二进制文件
- 前端通过 Vite 构建生成静态文件
- 后端编译时自动嵌入静态资源
- 最终生成单个可执行文件

## 3. 路由定义

### 3.1 前端路由
| 路由 | 用途 |
|------|------|
| `/` | 文件管理主页面 |
| `/search` | 搜索页面 |
| `/preview/:path` | 文件预览页面 |
| `/gui` | GUI配置页面 |

### 3.2 后端API路由
| 路由 | 方法 | 用途 |
|------|------|------|
| `/api/files` | GET | 获取文件列表 |
| `/api/files/upload` | POST | 上传文件 |
| `/api/files/download` | GET | 下载文件 |
| `/api/files/rename` | PUT | 重命名文件 |
| `/api/files/delete` | DELETE | 删除文件 |
| `/api/files/preview` | GET | 预览文件 |
| `/api/folders` | POST | 创建文件夹 |
| `/api/folders/rename` | PUT | 重命名文件夹 |
| `/api/folders/delete` | DELETE | 删除文件夹 |
| `/api/search` | GET | 搜索文件 |
| `/api/download/batch` | POST | 批量下载 |
| `/api/config` | GET | 获取配置 |
| `/api/server/status` | GET | 获取服务状态 |

## 4. API定义

### 4.1 TypeScript类型定义

```typescript
// 文件项
interface FileItem {
  name: string;
  path: string;
  is_dir: boolean;
  size: number;
  modified: string;
  created?: string;
  extension?: string;
  mime_type?: string;
}

// 文件列表响应
interface FileListResponse {
  items: FileItem[];
  current_path: string;
  parent_path?: string;
  total: number;
}

// 搜索请求
interface SearchRequest {
  query: string;
  path?: string;
  search_type: 'all' | 'file' | 'folder';
  recursive: boolean;
}

// 搜索结果
interface SearchResult {
  items: FileItem[];
  query: string;
  total: number;
}

// API响应包装
interface ApiResponse<T> {
  success: boolean;
  data?: T;
  error?: string;
  message?: string;
}

// 配置信息
interface AppConfig {
  port: number;
  log_level: string;
  shared_dir: string;
}

// 服务状态
interface ServerStatus {
  running: boolean;
  port: number;
  shared_dir: string;
  log_level: string;
}
```

### 4.2 请求/响应示例

#### 获取文件列表
```
GET /api/files?path=documents
Response: {
  success: true,
  data: {
    items: [
      { name: "report.pdf", path: "documents/report.pdf", is_dir: false, size: 1024000, ... }
    ],
    current_path: "documents",
    parent_path: "",
    total: 10
  }
}
```

#### 上传文件
```
POST /api/files/upload?path=documents
Body: multipart/form-data
Response: {
  success: true,
  data: [
    { name: "newfile.txt", path: "documents/newfile.txt", ... }
  ],
  message: "Files uploaded successfully"
}
```

#### 搜索文件
```
GET /api/search?query=report&search_type=file&recursive=true
Response: {
  success: true,
  data: {
    items: [
      { name: "report.pdf", path: "documents/report.pdf", ... }
    ],
    query: "report",
    total: 5
  }
}
```

## 5. 服务架构图

```mermaid
flowchart LR
    subgraph "Controller层"
        "file_handler"
        "folder_handler"
        "search_handler"
        "download_handler"
        "static_handler"
    end
    
    subgraph "Service层"
        "FileService"
    end
    
    subgraph "Repository层"
        "文件系统操作"
    end
    
    "file_handler" --> "FileService"
    "folder_handler" --> "FileService"
    "search_handler" --> "FileService"
    "download_handler" --> "FileService"
    "FileService" --> "文件系统操作"
```

## 6. 数据模型

### 6.1 文件系统数据模型
由于本项目直接操作文件系统，不需要传统数据库。文件和文件夹信息直接从文件系统获取。

```mermaid
erDiagram
    FILESYSTEM {
        string path PK
        string name
        boolean is_dir
        bigint size
        datetime modified
        datetime created
        string extension
        string mime_type
    }
```

### 6.2 配置数据存储
配置数据存储在命令行参数或GUI界面中，运行时保存在内存中。日志文件按日期滚动存储在 `logs/` 目录。

## 7. 部署架构

### 7.1 单文件部署
- 前端静态资源通过 rust-embed 嵌入到后端二进制文件
- 用户只需下载单个可执行文件即可运行
- 无需额外安装依赖或配置

### 7.2 平台支持
| 平台 | 文件格式 | 支持版本 |
|------|----------|----------|
| Windows | .exe | Windows 10+ |
| macOS | 可执行文件 | macOS 10.15+ |

## 8. 安全考虑

### 8.1 路径安全
- 所有文件操作路径必须验证是否在共享目录范围内
- 禁止访问共享目录外的文件
- 文件名验证，禁止特殊字符

### 8.2 文件名验证规则
- 禁止字符: `/`, `\`, `:`, `*`, `?`, `"`, `<`, `>`, `|`
- Windows保留名: CON, PRN, AUX, NUL, COM1-9, LPT1-9
- 禁止以空格或点开头/结尾

### 8.3 端口验证
- 端口范围: 80-65535
- 启动时检测端口占用
- 提供自动选择可用端口选项