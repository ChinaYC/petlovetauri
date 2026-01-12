# 在浏览器中使用 WASM 功能指南

## 问题说明

当你在浏览器中运行应用时（使用 `pnpm dev`），Tauri 的 Rust 功能不可用，因为 Tauri 只能在桌面应用中运行。但是，你可以通过 WebAssembly (WASM) 在浏览器中使用 Rust 功能。

## 快速开始

### 步骤 1: 安装 wasm-pack（如果还没有安装）

```bash
cargo install wasm-pack
```

如果 `wasm-pack` 不在 PATH 中，确保 Cargo bin 目录在 PATH 中：

```bash
export PATH=$HOME/.cargo/bin:$PATH
```

### 步骤 2: 安装 wasm32-unknown-unknown 目标（如果还没有安装）

```bash
rustup target add wasm32-unknown-unknown
```

### 步骤 3: 构建 WASM 模块

使用项目提供的脚本（会自动设置 Java 21）：

```bash
pnpm build:wasm:dev
```

或者手动构建：

```bash
# 确保使用 Java 21（如果需要）
source setup-java21.sh

# 构建 WASM
cd src-tauri-wasm
wasm-pack build --target web --out-dir ../../src/wasm --dev
cd ../..
```

### 步骤 4: 验证构建结果

构建成功后，应该看到 `src/wasm/` 目录，包含：
- `petlovetauri_wasm.js` - JavaScript 绑定文件
- `petlovetauri_wasm_bg.wasm` - WebAssembly 二进制文件
- 其他相关文件（`.d.ts`, `.wasm.d.ts` 等）

### 步骤 5: 启动开发服务器

```bash
pnpm dev
```

在浏览器中打开应用（通常是 `http://localhost:1420`），应该能看到：
- ✓ **WASM 模块已加载，可以使用 Rust 功能（通过 WASM）**

## 故障排除

### 问题 1: "wasm-pack: command not found"

**解决：**
```bash
# 安装 wasm-pack
cargo install wasm-pack

# 确保在 PATH 中
export PATH=$HOME/.cargo/bin:$PATH
```

### 问题 2: "rustup target add wasm32-unknown-unknown" 失败

**可能的原因：**
- 网络问题
- 权限问题

**解决：**
1. 检查网络连接
2. 尝试使用代理（如果在中国大陆）
3. 手动下载并安装 Rust 工具链

### 问题 3: WASM 模块加载失败

**检查：**
1. `src/wasm/` 目录是否存在
2. 浏览器控制台是否有错误信息
3. 是否运行了 `pnpm build:wasm:dev`

**解决：**
```bash
# 重新构建 WASM
pnpm build:wasm:dev

# 清理并重启开发服务器
rm -rf dist node_modules/.vite
pnpm dev
```

### 问题 4: "Unsupported class file major version 67"

**原因：** 使用了 Java 23 而不是 Java 21

**解决：**
```bash
# 使用项目脚本设置 Java 21
source setup-java21.sh

# 验证
java -version

# 重新构建
pnpm build:wasm:dev
```

## 使用说明

构建并启动后，在浏览器中：

1. **Greet 功能**：会显示 "Tauri 功能仅在桌面应用中可用"，这是正常的
2. **性能测试**：可以使用 Rust 功能（通过 WASM）：
   - 选择测试类型（斐波那契、质数、矩阵）
   - 输入测试值
   - 点击 "测试 Rust 性能" 按钮
   - 结果会显示 "(WASM)" 标记，表示使用了 WASM 版本

## 开发工作流

### 修改 WASM 代码后

1. 修改 `src-tauri-wasm/src/lib.rs`
2. 重新构建：`pnpm build:wasm:dev`
3. 刷新浏览器页面（Vite 会自动重新加载）

### 生产构建

```bash
# 构建生产版本的 WASM
pnpm build:wasm

# 构建前端
pnpm build
```

## 技术说明

- **WASM 模块位置**：`src/wasm/`
- **WASM 源代码**：`src-tauri-wasm/src/lib.rs`
- **加载逻辑**：`src/App.vue` 中的 `loadWasm()` 函数
- **Vite 配置**：`vite.config.ts` 中已配置 WASM 支持

## 相关文件

- `WASM_SETUP.md` - 详细的 WASM 设置指南
- `TROUBLESHOOTING.md` - 常见问题解答
- `package.json` - 包含 `build:wasm` 和 `build:wasm:dev` 脚本
