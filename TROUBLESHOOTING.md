# 故障排除指南

## WASM 相关问题

### ❌ 问题 1: "Unsupported class file major version 67"

**错误信息：**
```
Unsupported class file major version 67
```

**原因：**
- 使用了 Java 23 而不是 Java 21
- 本项目要求使用 Java 21

**解决方案：**

1. **检查当前 Java 版本：**
   ```bash
   java -version
   ```

2. **如果使用的是 Java 23 或其他版本，切换到 Java 21：**
   ```bash
   # macOS - 使用项目脚本（推荐）
   source setup-java21.sh
   
   # 或手动设置
   export JAVA_HOME=/Library/Java/JavaVirtualMachines/liberica-jdk-21.jdk/Contents/Home
   export PATH=$JAVA_HOME/bin:$PATH
   
   # 验证
   java -version
   ```

3. **清理 Gradle 缓存：**
   ```bash
   cd src-tauri/gen/android
   rm -rf .gradle build app/build
   ```

4. **永久设置：将 `JAVA_HOME` 添加到 `~/.zshrc`（见 README.md）**

5. **重新运行构建命令**

---

### ❌ 问题 2: "wasm 还是没有作用" 或 "WASM 模块未加载"

**错误信息：**
- 浏览器中显示："正在尝试加载 WASM 模块..."
- 调试信息：`wasmLoaded = false`
- 控制台错误：`Failed to load WASM module`

**原因：**
- WASM 模块未构建
- `wasm-pack` 未安装
- WASM 文件路径不正确

**解决方案：**

1. **检查 wasm-pack 是否已安装：**
   ```bash
   wasm-pack --version
   ```

2. **如果未安装，安装 wasm-pack：**
   ```bash
   cargo install wasm-pack
   ```
   
   如果遇到网络问题，可以：
   - 使用代理
   - 或从 [wasm-pack 官网](https://rustwasm.github.io/wasm-pack/installer/) 下载安装

3. **确保使用 Java 21（如果构建过程中涉及 Java）：**
   ```bash
   source setup-java21.sh
   ```

4. **构建 WASM 模块：**
   ```bash
   # 开发版本（推荐，构建更快）
   pnpm build:wasm:dev
   
   # 或生产版本
   pnpm build:wasm
   ```

5. **验证构建结果：**
   ```bash
   ls -la src/wasm/
   ```
   
   应该看到以下文件：
   - `petlovetauri_wasm.js`
   - `petlovetauri_wasm_bg.wasm`
   - 其他相关文件

6. **如果构建成功但仍无法加载，检查：**
   - 浏览器控制台的错误信息
   - Vite 开发服务器是否正常运行
   - 尝试清理缓存并重启：
     ```bash
     rm -rf dist node_modules/.vite
     pnpm dev
     ```

---

### ❌ 问题 3: "wasm-pack: command not found"

**错误信息：**
```
sh: wasm-pack: command not found
ELIFECYCLE  Command failed.
```

**原因：**
- `wasm-pack` 未安装
- `wasm-pack` 不在 PATH 中

**解决方案：**

1. **安装 wasm-pack：**
   ```bash
   cargo install wasm-pack
   ```

2. **确保 Cargo bin 目录在 PATH 中：**
   ```bash
   export PATH=$HOME/.cargo/bin:$PATH
   ```
   
   永久设置（添加到 `~/.zshrc` 或 `~/.bashrc`）：
   ```bash
   echo 'export PATH=$HOME/.cargo/bin:$PATH' >> ~/.zshrc
   source ~/.zshrc
   ```

3. **验证安装：**
   ```bash
   wasm-pack --version
   ```

---

### ❌ 问题 4: wasm-pack 下载 binaryen 失败

**错误信息：**
```
Error: failed to download from https://github.com/WebAssembly/binaryen/releases/download/version_117/binaryen-version_117-arm64-macos.tar.gz
To disable `wasm-opt`, add `wasm-opt = false` to your package metadata in your `Cargo.toml`.
```

**原因：**
- 网络问题导致无法从 GitHub 下载 binaryen
- binaryen 是 wasm-opt 工具，用于优化 WASM 文件大小（可选）

**解决方案（推荐）：禁用 wasm-opt**

在 `src-tauri-wasm/Cargo.toml` 中添加：
```toml
[package]
wasm-opt = false
```

**注意**：禁用 wasm-opt 后，WASM 文件可能会稍大一些，但功能完全正常。

**替代方案：使用本地下载的 binaryen**

如果你已经手动下载了 binaryen 文件：

1. **创建缓存目录**：
   ```bash
   mkdir -p ~/.cache/.wasm-pack
   ```

2. **复制文件到缓存目录**：
   ```bash
   cp /Users/liam/Downloads/binaryen-version_117-arm64-macos.tar.gz ~/.cache/.wasm-pack/
   ```

3. **重新运行构建命令**：
   ```bash
   pnpm build:wasm:dev
   ```

---

### ❌ 问题 5: WASM 模块加载失败，控制台显示路径错误

**错误信息：**
```
Failed to fetch dynamically imported module: http://localhost:1420/wasm/petlovetauri_wasm.js
```

**原因：**
- WASM 文件路径配置不正确
- Vite 未正确服务 WASM 文件

**解决方案：**

1. **检查 WASM 文件是否存在：**
   ```bash
   ls -la src/wasm/
   ```

2. **如果文件不存在，重新构建：**
   ```bash
   pnpm build:wasm:dev
   ```

3. **检查 Vite 配置：**
   
   确保 `vite.config.ts` 中包含：
   ```typescript
   assetsInclude: ['**/*.wasm'],
   ```

4. **清理并重启开发服务器：**
   ```bash
   rm -rf dist node_modules/.vite
   pnpm dev
   ```

---

## Tauri 相关问题

### ❌ 问题 6: "当前在浏览器中运行，Rust 功能不可用"

**错误信息：**
- 页面显示："⚠️ 当前在浏览器中运行，Tauri Rust 功能不可用"
- `isTauriEnv = false`

**原因：**
- 这是正常现象！Tauri 的 Rust 后端只能在桌面应用中运行
- 在浏览器中需要使用 WASM 来运行 Rust 代码

**解决方案：**

1. **如果要在浏览器中使用 Rust 功能，使用 WASM：**
   ```bash
   # 构建 WASM 模块
   pnpm build:wasm:dev
   
   # 启动开发服务器
   pnpm dev
   ```
   
   构建成功后，页面应该显示：
   - "✓ WASM 模块已加载，可以使用 Rust 功能（通过 WASM）"

2. **如果要使用完整的 Tauri 功能，启动桌面应用：**
   ```bash
   pnpm tauri dev
   ```

---

### ❌ 问题 7: Tauri 命令调用失败

**错误信息：**
```
Error invoking remote: command 'xxx' not found
```

**原因：**
- Rust 后端中未定义对应的命令
- 命令名称不匹配

**解决方案：**

1. **检查 Rust 后端代码：**
   
   在 `src-tauri/src/main.rs` 或 `src-tauri/src/lib.rs` 中确认命令已正确定义：
   ```rust
   #[tauri::command]
   fn greet(name: &str) -> String {
       format!("Hello, {}! You've been greeted from Rust!", name)
   }
   ```

2. **确保命令已注册：**
   ```rust
   .invoke_handler(tauri::generate_handler![greet, other_command])
   ```

3. **检查前端调用：**
   ```typescript
   import { invoke } from "@tauri-apps/api/core";
   const result = await invoke("greet", { name: "World" });
   ```

---

### ❌ 问题 8: `npm run tauri build` 后看不到 Rust 方法

**错误信息：**
- 构建后的 Tauri 应用中，Rust 方法不可用
- `npm run dev` 可以看到（使用 WASM），但构建后看不到

**原因：**
- 构建时 WASM 文件没有被包含到 `dist` 目录
- Tauri 环境检测可能有问题
- 构建配置可能不正确

**解决方案：**

1. **确保在构建前先构建 WASM 模块：**
   ```bash
   # 先构建 WASM（生产版本）
   pnpm build:wasm
   
   # 然后构建前端
   pnpm build
   
   # 最后构建 Tauri 应用
   pnpm tauri build
   ```

2. **检查构建后的 `dist` 目录是否包含 WASM 文件：**
   ```bash
   ls -la dist/wasm/  # 或 dist/assets/
   ```

3. **如果 WASM 文件不存在，检查 Vite 配置：**
   
   确保 `vite.config.ts` 中的构建配置正确：
   ```typescript
   build: {
     rollupOptions: {
       output: {
         assetFileNames: (assetInfo) => {
           if (assetInfo.name?.endsWith('.wasm')) {
             return 'wasm/[name][extname]';
           }
           return 'assets/[name]-[hash][extname]';
         },
       },
     },
   },
   ```

4. **在 Tauri 应用中，应该优先使用 Tauri 的 Rust 后端：**
   
   - 如果检测到 Tauri 环境（`isTauriEnv = true`），应该使用 `invoke()` 调用 Rust 后端
   - 只有在非 Tauri 环境（浏览器）中才使用 WASM
   - 检查 `src/App.vue` 中的环境检测逻辑是否正确

5. **验证 Tauri 环境检测：**
   
   在构建后的应用中，打开开发者工具（如果可用），检查：
   - `window.__TAURI__` 是否存在
   - `window.__TAURI_INTERNALS__` 是否存在
   - 控制台是否有 Tauri 相关的错误

6. **如果问题仍然存在，尝试：**
   ```bash
   # 清理所有构建产物
   rm -rf dist src-tauri/target
   
   # 重新构建 WASM
   pnpm build:wasm
   
   # 重新构建前端
   pnpm build
   
   # 重新构建 Tauri
   pnpm tauri build
   ```

---

## Gradle 构建问题

### ❌ 问题 9: Gradle 构建失败 - "Unresolved reference 'exec'"

**错误信息：**
```
Unresolved reference 'exec'
```

**原因：**
- 升级到 Gradle 9.0 后，`project.exec` API 已被弃用
- 需要使用 `ExecOperations` 通过依赖注入的方式

**解决方案：**

1. 将 `BuildTask` 类改为 `abstract class`
2. 添加 `ExecOperations` 的依赖注入：
   ```kotlin
   @get:Inject
   abstract val execOperations: ExecOperations
   ```
3. 导入必要的类：`org.gradle.process.ExecOperations` 和 `javax.inject.Inject`
4. 使用 `execOperations.exec` 替代 `project.exec`
5. 本项目已修复此问题，如果重新初始化项目，可能需要重新应用修复

---

### ❌ 问题 10: Gradle 构建失败 - Android Gradle Plugin 不兼容

**原因：**
- 升级 Gradle 9.0 后，可能需要升级 Android Gradle Plugin (AGP)

**解决：**
1. 检查 `src-tauri/gen/android/build.gradle.kts` 中的 AGP 版本
2. 如果使用的是 AGP 8.5.1 或更早版本，可能需要升级到 AGP 8.7+ 或 9.0+
3. 更新 `build.gradle.kts` 中的 `com.android.tools.build:gradle` 版本
4. 重新运行构建命令

---

### ❌ 问题 11: Gradle 构建失败 - 其他错误

**解决：**
- 检查网络连接，Gradle 首次运行需要下载依赖
- 也可以尝试在 Android Studio 中打开 `src-tauri/gen/android` 目录手动同步

---

## Vite 相关问题

### ❌ 问题 12: 预览服务器端口被占用

**错误信息：**
```
Error: Port 4173 is already in use
```

**原因：**
- 端口 4173 已被其他进程占用
- 可能是之前运行的预览服务器没有正确关闭

**解决方案：**

**方案 1：关闭占用端口的进程（推荐）**

1. **查找占用端口的进程：**
   ```bash
   lsof -ti:4173
   ```

2. **关闭进程：**
   ```bash
   # 如果只有一个进程
   kill $(lsof -ti:4173)
   
   # 如果有多个进程，逐个关闭
   kill 15575 43812  # 替换为实际的进程 ID
   ```

3. **重新运行预览：**
   ```bash
   pnpm preview
   ```

**方案 2：使用其他端口**

```bash
# 使用指定端口（例如 4174）
pnpm preview --port 4174

# 然后在浏览器中打开 http://localhost:4174
```

**方案 3：让 Vite 自动选择可用端口**

项目已配置 `strictPort: false`，如果端口被占用，Vite 会自动尝试下一个可用端口。查看终端输出，会显示实际使用的端口。

**预防措施：**

- 使用完预览服务器后，按 `Ctrl+C` 正确关闭
- 如果意外关闭终端，记得关闭残留的进程
