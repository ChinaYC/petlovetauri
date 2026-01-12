# WASM 模块构建指南

## 问题说明

如果遇到以下问题：
1. **"Unsupported class file major version 67"** - 这表示使用了 Java 23，但项目需要使用 Java 21
2. **"wasm 还是没有作用"** - WASM 模块未构建或加载失败

## 解决步骤

### 1. 确保使用 Java 21

**检查当前 Java 版本：**
```bash
java -version
```

**如果显示的不是 Java 21，设置 Java 21：**

```bash
# macOS - 使用项目提供的脚本
export JAVA_HOME=/Library/Java/JavaVirtualMachines/liberica-jdk-21.jdk/Contents/Home
export PATH=$JAVA_HOME/bin:$PATH

# 或者使用脚本
source setup-java21.sh

# 验证
java -version
```

**永久设置（推荐）：**

将以下内容添加到 `~/.zshrc` 或 `~/.bashrc`：

```bash
export JAVA_HOME=/Library/Java/JavaVirtualMachines/liberica-jdk-21.jdk/Contents/Home
export PATH=$JAVA_HOME/bin:$PATH
```

然后运行：
```bash
source ~/.zshrc  # 或 source ~/.bashrc
```

### 2. 安装 wasm-pack

**使用 Cargo 安装（推荐）：**
```bash
cargo install wasm-pack
```

**如果遇到网络问题，可以：**
- 使用代理
- 或者从 [wasm-pack 官网](https://rustwasm.github.io/wasm-pack/installer/) 下载安装

**验证安装：**
```bash
wasm-pack --version
```

### 3. 清理 Gradle 缓存（如果遇到 Java 版本问题）

```bash
cd src-tauri/gen/android
rm -rf .gradle build app/build
```

### 4. 构建 WASM 模块

**使用项目脚本（自动使用 Java 21）：**
```bash
pnpm build:wasm:dev
```

**或者手动构建：**
```bash
# 确保使用 Java 21
export JAVA_HOME=/Library/Java/JavaVirtualMachines/liberica-jdk-21.jdk/Contents/Home
export PATH=$JAVA_HOME/bin:$PATH

# 构建 WASM
cd src-tauri-wasm
wasm-pack build --target web --out-dir ../../src/wasm --dev
```

### 5. 验证构建结果

构建成功后，应该看到 `src/wasm/` 目录，包含：
- `petlovetauri_wasm.js`
- `petlovetauri_wasm_bg.wasm`
- 其他相关文件

### 6. 启动开发服务器

```bash
pnpm dev
```

在浏览器中打开应用，应该能看到：
- ✓ WASM 模块已加载，可以使用 Rust 功能（通过 WASM）

## 故障排除

### 问题 1: "wasm-pack: command not found"

**解决：**
```bash
# 安装 wasm-pack
cargo install wasm-pack

# 或者添加到 PATH
export PATH=$HOME/.cargo/bin:$PATH
```

### 问题 2: "Unsupported class file major version 67"

**原因：** 使用了 Java 23 而不是 Java 21

**解决：**
1. 确保 JAVA_HOME 指向 Java 21
2. 清理 Gradle 缓存
3. 重新构建

### 问题 3: WASM 模块加载失败

**检查：**
1. `src/wasm/` 目录是否存在
2. 浏览器控制台是否有错误信息
3. 检查 Vite 配置是否正确

**解决：**
```bash
# 重新构建 WASM
pnpm build:wasm:dev

# 清理并重启开发服务器
rm -rf dist node_modules/.vite
pnpm dev
```

## 快速命令参考

```bash
# 设置 Java 21
source setup-java21.sh

# 构建 WASM（开发版本）
pnpm build:wasm:dev

# 构建 WASM（生产版本）
pnpm build:wasm

# 启动开发服务器
pnpm dev
```
