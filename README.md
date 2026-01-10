# Tauri + Vue + TypeScript

This template should help get you started developing with Vue 3 and TypeScript in Vite. The template uses Vue 3 `<script setup>` SFCs, check out the [script setup docs](https://v3.vuejs.org/api/sfc-script-setup.html#sfc-script-setup) to learn more.

## Recommended IDE Setup

- [VS Code](https://code.visualstudio.com/) + [Vue - Official](https://marketplace.visualstudio.com/items?itemName=Vue.volar) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)

# Tauri + Vue + TypeScript

This template should help get you started developing with Vue 3 and TypeScript in Vite. The template uses Vue 3 `<script setup>` SFCs, check out the [script setup docs](https://v3.vuejs.org/api/sfc-script-setup.html#sfc-script-setup) to learn more.

Tauri CLI 命令
查看所有可用命令
npm run tauri -- --help
# 或
pnpm tauri -- --help


## 安装依赖

# 使用 npm
npm install

# 或使用 pnpm（推荐，项目配置使用 pnpm）
pnpm install


# 启动 Tauri 开发模式（会同时启动前端和桌面应用）
npm run tauri dev
# 或
pnpm tauri dev


# 仅启动前端开发服务器
npm run dev
# 或
pnpm dev

# 预览生产构建的前端
npm run dev
# 或
pnpm dev

# 预览生产构建的前端
npm run preview
# 或
pnpm preview

# 构建生产版本（默认构建当前平台）
npm run tauri build
# 或
pnpm tauri build

# 构建 Windows 版本（在 macOS/Linux 上需要交叉编译）
# 首先安装 Windows 目标平台：
# rustup target add x86_64-pc-windows-msvc
# 然后构建：
pnpm tauri build --target x86_64-pc-windows-msvc

# 或者构建所有平台（需要在对应平台上构建，或使用 CI/CD）
# macOS: pnpm tauri build --target aarch64-apple-darwin 或 x86_64-apple-darwin
# Linux: pnpm tauri build --target x86_64-unknown-linux-gnu
# Windows: pnpm tauri build --target x86_64-pc-windows-msvc

# 仅构建前端（不打包桌面应用）
npm run build
# 或
pnpm build

## 关于 Rust 功能在浏览器中的使用

### ⚠️ 重要说明

**Tauri 的 Rust 后端只能在桌面应用和移动应用中运行，不能通过浏览器直接访问。**

如果你将项目部署到服务器，用户通过浏览器访问：
- ❌ **不能使用 Tauri 的 Rust 功能**（`invoke` 调用会失败）
- ✅ **可以使用前端 JavaScript/TypeScript 功能**
- ✅ **可以通过 WebAssembly (WASM) 在浏览器中运行 Rust 代码**

### 解决方案

#### 方案 1：使用 WebAssembly（推荐）

将 Rust 代码编译为 WebAssembly，这样可以在浏览器中运行：

1. **安装 wasm-pack**
   ```bash
   cargo install wasm-pack
   ```

2. **创建 WASM 项目**
   ```bash
   # 在项目根目录创建 wasm 子项目
   cd src-tauri-wasm
   wasm-pack build --target web
   ```

3. **在前端中使用 WASM**
   ```typescript
   import init, { calculate_fibonacci_wasm } from './wasm/pkg/petlovetauri_wasm';
   
   await init();
   const result = calculate_fibonacci_wasm(100);
   ```

#### 方案 2：创建 Rust Web API 服务

将 Rust 代码改为 Web API（使用 Actix-web 或 Rocket）：

```rust
// 使用 Actix-web 创建 Web API
use actix_web::{web, App, HttpServer, Result};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .route("/api/fibonacci", web::post().to(calculate_fibonacci))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
```

然后在前端通过 HTTP 请求调用：
```typescript
const response = await fetch('/api/fibonacci', {
  method: 'POST',
  body: JSON.stringify({ n: 100 })
});
```

#### 方案 3：混合方案

- **桌面应用**：使用 Tauri（完整的 Rust 功能）
- **Web 版本**：使用 WebAssembly 或 Web API

### 当前项目的处理方式

项目已经检测 Tauri 环境，如果不在 Tauri 环境中：
- 显示提示信息："Rust 功能仅在 Tauri 桌面应用中可用"
- 仍然可以使用 Vue/JavaScript 的前端功能进行测试

## Android 构建

Tauri 2.0 支持构建 Android 应用。在构建之前，需要完成以下准备工作：

### 前置要求

#### 1. 安装 Android Studio 和 NDK

**步骤 1.1：安装 Android Studio**
- 从 [Android 开发者网站](https://developer.android.com/studio) 下载并安装 Android Studio
- 启动 Android Studio，完成初始设置向导

**步骤 1.2：安装 Android SDK 和 NDK**
1. 打开 Android Studio
2. 进入 SDK Manager：
   - macOS: `Android Studio` → `Settings` → `Appearance & Behavior` → `System Settings` → `Android SDK`
   - 或使用菜单：`Tools` → `SDK Manager`
3. 在 "SDK Platforms" 标签页中，至少安装一个 Android 平台（推荐 Android 13.0 (API 33) 或更高版本）
4. 切换到 "SDK Tools" 标签页，勾选以下工具：
   - ✅ Android SDK Build-Tools
   - ✅ Android SDK Command-line Tools
   - ✅ Android SDK Platform-Tools
   - ✅ **NDK (Side by side)** ⚠️ **必须安装**
   - ✅ CMake（可选，但推荐）
5. 点击 "Apply" 安装所有选中的工具

**步骤 1.3：确认 NDK 安装位置**
安装完成后，NDK 通常位于：
- macOS: `~/Library/Android/sdk/ndk/<版本号>`
- Linux: `~/Android/Sdk/ndk/<版本号>`
- Windows: `%LOCALAPPDATA%\Android\Sdk\ndk\<版本号>`

可以通过以下命令查看已安装的 NDK 版本：
```bash
ls $ANDROID_HOME/ndk/
```

#### 2. 安装和配置 Java ⚠️ **重要**

**步骤 2.1：Java 版本要求**
- **Gradle 9.0 支持 Java 17 到 Java 24**（包括 Java 23）
- 推荐使用 Java 21（LTS 版本）或 Java 23
- 如果使用 Gradle 8.9 或更早版本，仅支持 Java 8 到 Java 21

**注意**：本项目已升级到 Gradle 9.0，因此可以使用 Java 17、21 或 23

**检查当前 Java 版本：**
```bash
java -version
```

**macOS 上切换 Java 版本：**
```bash
# 查看所有已安装的 Java 版本
/usr/libexec/java_home -V

# 切换到 Java 23（Gradle 9.0 支持）
export JAVA_HOME=$(/usr/libexec/java_home -v 23)

# 或切换到 Java 21（LTS 版本，推荐）
export JAVA_HOME=$(/usr/libexec/java_home -v 21)

# 或切换到 Java 17（LTS 版本）
export JAVA_HOME=$(/usr/libexec/java_home -v 17)

# 验证切换是否成功
java -version
```

**步骤 2.2：设置 JAVA_HOME**
```bash
# macOS（优先使用 Java 23，如果没有则使用 Java 21 或 Java 17）
export JAVA_HOME=$(/usr/libexec/java_home -v 23 2>/dev/null || /usr/libexec/java_home -v 21 2>/dev/null || /usr/libexec/java_home -v 17 2>/dev/null || /usr/libexec/java_home)

# Linux（根据你的 Java 安装路径调整）
export JAVA_HOME=/usr/lib/jvm/java-23-openjdk-amd64
# 或
export JAVA_HOME=/usr/lib/jvm/java-21-openjdk-amd64
# 或
export JAVA_HOME=/usr/lib/jvm/java-17-openjdk-amd64
```

**步骤 2.3：设置 ANDROID_HOME**
```bash
# macOS
export ANDROID_HOME=$HOME/Library/Android/sdk

# Linux
export ANDROID_HOME=$HOME/Android/Sdk

# 添加到 PATH
export PATH=$PATH:$ANDROID_HOME/tools
export PATH=$PATH:$ANDROID_HOME/platform-tools
export PATH=$PATH:$ANDROID_HOME/cmdline-tools/latest/bin
```

**步骤 2.4：设置 NDK_HOME** ⚠️ **重要**
```bash
# 首先找到你的 NDK 版本号（例如：26.1.10909125）
ls $ANDROID_HOME/ndk/

# 然后设置 NDK_HOME（替换 <版本号> 为实际的版本号）
export NDK_HOME=$ANDROID_HOME/ndk/<版本号>
# 例如：export NDK_HOME=$ANDROID_HOME/ndk/26.1.10909125
```

**步骤 2.5：永久设置环境变量（推荐）**
将上述环境变量添加到你的 shell 配置文件中：

```bash
# macOS (zsh) - 优先使用 Java 23，如果没有则使用 Java 21 或 Java 17
echo 'export JAVA_HOME=$(/usr/libexec/java_home -v 23 2>/dev/null || /usr/libexec/java_home -v 21 2>/dev/null || /usr/libexec/java_home -v 17 2>/dev/null || /usr/libexec/java_home)' >> ~/.zshrc
echo 'export ANDROID_HOME=$HOME/Library/Android/sdk' >> ~/.zshrc
echo 'export PATH=$PATH:$ANDROID_HOME/tools' >> ~/.zshrc
echo 'export PATH=$PATH:$ANDROID_HOME/platform-tools' >> ~/.zshrc
echo 'export PATH=$PATH:$ANDROID_HOME/cmdline-tools/latest/bin' >> ~/.zshrc
echo 'export NDK_HOME=$ANDROID_HOME/ndk/<版本号>' >> ~/.zshrc
source ~/.zshrc

# Linux (bash)
echo 'export ANDROID_HOME=$HOME/Android/Sdk' >> ~/.bashrc
echo 'export PATH=$PATH:$ANDROID_HOME/tools' >> ~/.bashrc
echo 'export PATH=$PATH:$ANDROID_HOME/platform-tools' >> ~/.bashrc
echo 'export NDK_HOME=$ANDROID_HOME/ndk/<版本号>' >> ~/.bashrc
source ~/.bashrc
```

**验证环境变量设置：**
```bash
echo "JAVA_HOME: $JAVA_HOME"
echo "ANDROID_HOME: $ANDROID_HOME"
echo "NDK_HOME: $NDK_HOME"
```

#### 3. 安装 Rust Android 目标

```bash
# 安装 Android 目标平台（ARM64 - 现代 Android 设备）
rustup target add aarch64-linux-android

# 安装 Android 目标平台（x86_64 - 模拟器和部分设备）
rustup target add x86_64-linux-android

# 安装 Android 目标平台（ARMv7 - 旧设备，可选）
rustup target add armv7-linux-androideabi
```

### 初始化 Android 项目

**重要：在首次构建 Android 应用之前，必须先初始化 Android 项目**

**步骤 4.1：运行初始化命令**
```bash
# 初始化 Android 项目（生成 Android Studio 项目结构）
pnpm tauri android init
```

**步骤 4.2：验证初始化结果**
初始化成功后，应该会看到：
- ✅ `victory: Project generated successfully!`
- ✅ `src-tauri/gen/android` 目录被创建

如果看到 `NDK_HOME` 环境变量未设置的警告：

1. 确认已按照"前置要求"第 2 步设置了 `NDK_HOME`
2. 重新打开终端或运行 `source ~/.zshrc`（或 `source ~/.bashrc`）
3. 再次运行 `pnpm tauri android init`

**初始化命令会：**
- 在 `src-tauri/gen/android` 目录下生成 Android Studio 项目
- 创建必要的 Gradle 配置文件
- 设置 Android 应用的基本结构

### 构建 Android 应用

**步骤 5.1：开发模式（推荐先测试）**
```bash
# 开发模式（在 Android 设备或模拟器上运行）
# 确保设备已连接或模拟器已启动
pnpm tauri android dev
```

**步骤 5.2：构建生产版本**
```bash
# 构建 Android APK（用于直接安装）
pnpm tauri android build 

# 构建 Android App Bundle (AAB) - 用于 Google Play 发布
pnpm tauri android build --bundle
```

构建产物位置：
- APK: `src-tauri/gen/android/app/build/outputs/apk/`
- AAB: `src-tauri/gen/android/app/build/outputs/bundle/`

### APK 签名配置

**重要：APK 必须签名才能在手机上安装**

项目已配置调试签名密钥，可以直接安装到手机。签名配置位于 `src-tauri/gen/android/app/build.gradle.kts`。

**当前配置（调试签名）：**
- 密钥库文件：`src-tauri/gen/android/app/debug.keystore`
- 密钥库密码：`android`
- 密钥别名：`androiddebugkey`
- 密钥密码：`android`

**生成正式发布密钥（可选）：**

如果需要发布到应用商店，建议生成正式的发布密钥：

```bash
cd src-tauri/gen/android/app

# 生成发布密钥库（会提示输入密码和信息）
keytool -genkey -v -keystore release.keystore -alias release -keyalg RSA -keysize 2048 -validity 10000

# 然后修改 build.gradle.kts 中的 release signingConfig：
# signingConfigs {
#     create("release") {
#         storeFile = file("release.keystore")
#         storePassword = "你的密钥库密码"
#         keyAlias = "release"
#         keyPassword = "你的密钥密码"
#     }
# }
```

**注意：**
- 调试密钥仅用于开发和测试
- 正式发布应使用独立的发布密钥
- 请妥善保管密钥库文件和密码，丢失后无法更新应用

### 故障排除

**问题 1：`NDK_HOME` 环境变量未设置**
- 解决：按照"前置要求"第 2 步设置 `NDK_HOME`，然后重新运行 `pnpm tauri android init`

**问题 2：Android 项目目录不存在**
- 解决：运行 `pnpm tauri android init` 初始化项目

**问题 3：找不到 Android SDK**
- 解决：确认 `ANDROID_HOME` 环境变量已正确设置，路径指向 Android SDK 安装目录

**问题 4：Rust 目标平台未安装**
- 解决：运行 `rustup target add aarch64-linux-android` 等命令安装所需的目标平台

**问题 5：Gradle 构建失败 - "Unsupported class file major version 67"**
- **原因**：Java 版本不兼容。如果使用 Gradle 8.9 或更早版本，仅支持 Java 8 到 Java 21
- **解决方案 A：升级 Gradle 到 9.0（推荐）**
  - 本项目已升级到 Gradle 9.0，支持 Java 17 到 24（包括 Java 23）
  - 如果项目使用的是旧版本，可以手动升级：
    ```bash
    # 编辑 gradle-wrapper.properties 文件
    # 将 distributionUrl 中的版本改为 9.0
    # 例如：distributionUrl=https\://services.gradle.org/distributions/gradle-9.0-bin.zip
    ```
- **解决方案 B：降级 Java 版本**
  1. 检查当前 Java 版本：`java -version`
  2. 如果使用的是 Java 23 或更高版本，切换到 Java 21 或 Java 17：
     ```bash
     # macOS
     export JAVA_HOME=$(/usr/libexec/java_home -v 21)
     # 或
     export JAVA_HOME=$(/usr/libexec/java_home -v 17)
     
     # 验证
     java -version
     ```
  3. 永久设置：将 `JAVA_HOME` 添加到 `~/.zshrc`（见"前置要求"第 2.5 步）
  4. 重新运行构建命令

**问题 6：Gradle 构建失败 - "Unresolved reference 'exec'" 或 Kotlin 编译错误**
- **原因**：升级到 Gradle 9.0 后，`project.exec` API 已被弃用，需要使用 `ExecOperations` 通过依赖注入的方式
- **解决**：
  1. 将 `BuildTask` 类改为 `abstract class`
  2. 添加 `ExecOperations` 的依赖注入：
     ```kotlin
     @get:Inject
     abstract val execOperations: ExecOperations
     ```
  3. 导入必要的类：`org.gradle.process.ExecOperations` 和 `javax.inject.Inject`
  4. 使用 `execOperations.exec` 替代 `project.exec`：
     ```kotlin
     execOperations.exec { spec: ExecSpec ->
         spec.workingDir = File(project.projectDir, rootDirRel)
         spec.executable = executable
         spec.args = baseArgs
     }.assertNormalExitValue()
     ```
  5. 本项目已修复此问题，如果重新初始化项目，可能需要重新应用修复

**问题 7：Gradle 构建失败 - Android Gradle Plugin 不兼容**
- **原因**：升级 Gradle 9.0 后，可能需要升级 Android Gradle Plugin (AGP)
- **解决**：
  1. 检查 `src-tauri/gen/android/build.gradle.kts` 中的 AGP 版本
  2. 如果使用的是 AGP 8.5.1 或更早版本，可能需要升级到 AGP 8.7+ 或 9.0+
  3. 更新 `build.gradle.kts` 中的 `com.android.tools.build:gradle` 版本
  4. 重新运行构建命令

**问题 8：Gradle 构建失败 - 其他错误**
- 解决：检查网络连接，Gradle 首次运行需要下载依赖；也可以尝试在 Android Studio 中打开 `src-tauri/gen/android` 目录手动同步

### 升级 Gradle 版本（可选）

**当前项目已升级到 Gradle 9.0**，支持 Java 17 到 24（包括 Java 23）。

如果需要手动升级或更新 Gradle 版本：

1. **编辑 Gradle Wrapper 配置文件**
   ```bash
   # 编辑文件
   vim src-tauri/gen/android/gradle/wrapper/gradle-wrapper.properties
   
   # 修改 distributionUrl 中的版本号
   # 例如：gradle-9.0-bin.zip 改为 gradle-9.1-bin.zip
   ```

2. **验证 Gradle 版本**
   ```bash
   cd src-tauri/gen/android
   ./gradlew --version
   ```

3. **注意事项**
   - Gradle 9.0+ 需要 Java 17 或更高版本
   - 升级 Gradle 后，可能需要同步升级 Android Gradle Plugin (AGP)
   - 检查 AGP 与 Gradle 版本的兼容性矩阵

### 配置文件

- `src-tauri/tauri-mobile.toml` - 移动平台配置（Android/iOS）
- `src-tauri/tauri.conf.json` - 桌面和通用配置
- `src-tauri/gen/android/gradle/wrapper/gradle-wrapper.properties` - Gradle Wrapper 配置