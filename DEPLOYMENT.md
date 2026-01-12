# 部署指南

## 预览 vs 生产部署

### `pnpm preview` 和 nginx 部署的对比

#### ✅ 相同点

1. **代码完全相同**
   - 都使用 `dist/` 目录中的构建产物
   - 代码都是生产构建（已优化、压缩、tree-shaking）
   - 功能和行为完全一致

2. **性能优化相同**
   - 代码压缩和混淆
   - 资源优化
   - 文件大小相同

#### ⚠️ 不同点

1. **HTTP 服务器**
   - **Vite preview**：使用 Vite 的预览服务器（开发工具）
   - **nginx**：生产级 Web 服务器（性能更好，功能更丰富）

2. **网络延迟**
   - **Vite preview**：localhost（几乎无延迟）
   - **nginx**：取决于服务器位置和网络条件

3. **服务器性能**
   - **Vite preview**：适合本地测试
   - **nginx**：经过优化，支持高并发、缓存、压缩等

4. **配置需求**
   - **Vite preview**：开箱即用
   - **nginx**：需要配置 WASM MIME 类型、缓存、压缩等

5. **HTTPS**
   - **Vite preview**：通常使用 HTTP
   - **nginx**：生产环境通常使用 HTTPS

## 部署到 nginx

### 步骤 1: 构建应用

```bash
# 构建 WASM（如果需要）
pnpm build:wasm

# 构建前端
pnpm build
```

### 步骤 2: 复制文件到服务器

```bash
# 将 dist/ 目录复制到服务器
scp -r dist/ user@your-server:/var/www/petlovetauri/
```

### 步骤 3: 配置 nginx

参考 `nginx.conf.example` 文件，主要配置点：

1. **WASM MIME 类型**（重要！）
   ```nginx
   location ~* \.wasm$ {
       add_header Content-Type application/wasm;
   }
   ```

2. **SPA 路由支持**
   ```nginx
   location / {
       try_files $uri $uri/ /index.html;
   }
   ```

3. **缓存配置**
   ```nginx
   location /wasm/ {
       expires 1y;
       add_header Cache-Control "public, immutable";
   }
   ```

### 步骤 4: 验证部署

1. 检查 WASM 文件是否可访问
2. 测试应用功能是否正常
3. 检查浏览器控制台是否有错误

## 性能对比

### 本地预览 (`pnpm preview`)
- ✅ 快速测试构建结果
- ✅ 无需配置
- ⚠️ 不适合性能测试（网络延迟几乎为 0）

### nginx 部署
- ✅ 真实的生产环境
- ✅ 更好的性能（缓存、压缩）
- ✅ 支持 HTTPS
- ⚠️ 需要配置

## 建议

1. **开发阶段**：使用 `pnpm preview` 快速验证构建结果
2. **性能测试**：在真实的 nginx 环境中测试（考虑网络延迟）
3. **生产部署**：使用 nginx 配置（参考 `nginx.conf.example`）

## 常见问题

### Q: 预览和部署的页面效果一样吗？

**A:** 代码和功能完全一样，但：
- 网络延迟不同（本地 vs 远程）
- 服务器性能不同（Vite preview vs nginx）
- 配置可能不同（nginx 需要额外配置）

### Q: 为什么部署后 WASM 无法加载？

**A:** 可能是 nginx 没有正确配置 WASM 的 MIME 类型。参考 `nginx.conf.example` 中的配置。

### Q: 如何测试真实的性能？

**A:** 部署到 nginx 服务器后，从远程访问测试，这样才能获得真实的网络延迟和性能数据。
