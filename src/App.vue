<script setup lang="ts">
  import { ref, onMounted } from "vue";
  import { invoke } from "@tauri-apps/api/core";
  
  const greetMsg = ref("");
  const name = ref("");
  
  // 性能测试相关状态
  const vueResult = ref("");
  const rustResult = ref("");
  const vueTime = ref<number | null>(null);
  const rustTime = ref<number | null>(null);
  const testInput = ref("100000"); // 默认更大的测试值
  const testType = ref<"fibonacci" | "primes" | "matrix">("primes");
  
  // 使用响应式变量存储 Tauri 环境状态
  const isTauriEnv = ref(false);
  
  // WASM 模块相关
  const wasmModule = ref<any>(null);
  const wasmLoaded = ref(false);
  
  // 检测是否在 Tauri 环境中（多种方式检测）
  function checkTauri(): boolean {
    if (typeof window === "undefined") return false;
    
    // 方法1: 检查 __TAURI__ 对象
    if ("__TAURI__" in window) {
      return true;
    }
    
    // 方法2: 检查 __TAURI_INTERNALS__ 对象（Tauri 2.0）
    if ("__TAURI_INTERNALS__" in window) {
      return true;
    }
    
    // 方法3: 检查 window.__TAURI_METADATA__
    const win = window as any;
    if (win.__TAURI_METADATA__) {
      return true;
    }
    
    return false;
  }
  
  // 使用 Tauri API 直接检测（更可靠的方法）
  async function checkTauriWithAPI(): Promise<boolean> {
    try {
      // 尝试调用一个简单的 Tauri 命令来检测环境
      await invoke("greet", { name: "test" });
      return true;
    } catch (error) {
      // 如果调用失败，说明不在 Tauri 环境中或命令不存在
      console.log("Tauri API 检测失败:", error);
      return false;
    }
  }
  
  // 加载 WASM 模块
  async function loadWasm(): Promise<boolean> {
    if (wasmLoaded.value && wasmModule.value) {
      console.log("WASM 已经加载");
      return true;
    }

    try {
      console.log("开始加载 WASM 模块...");
      
      // 使用 Vite 的动态导入，尝试从 src/wasm 目录加载
      // 注意：这个路径是相对于项目根目录的，Vite 会自动处理
      let wasm: any = null;
      let lastError: any = null;
      
      // 尝试多个可能的导入路径
      // 注意：使用字符串拼接来避免 TypeScript 和 Vite 的静态分析
      // WASM 文件位置：
      // - 开发环境：src/wasm/ 或 public/wasm/
      // - 生产构建：public/wasm/ 会被复制到 dist/wasm/，访问路径为 /wasm/
      const possiblePaths = [
        '/wasm/' + 'petlovetauri_wasm.js', // 生产构建路径（public/wasm/ -> dist/wasm/）
        './wasm/' + 'petlovetauri_wasm.js', // 开发环境：从 src/App.vue 访问 src/wasm/
        '/src/wasm/petlovetauri_wasm.js', // 绝对路径（开发环境）
        '../wasm/' + 'petlovetauri_wasm.js', // 从 src/ 向上到项目根目录，然后找 wasm/
      ];
      
      for (const path of possiblePaths) {
        try {
          console.log(`尝试从路径加载 WASM: ${path}`);
          // 使用动态 import 和 @vite-ignore，避免构建时检查文件是否存在
          wasm = await import(/* @vite-ignore */ path);
          console.log(`成功从 ${path} 加载 WASM 模块:`, wasm);
          break;
        } catch (err: any) {
          console.log(`从 ${path} 加载失败:`, err?.message || err);
          lastError = err;
          continue;
        }
      }
      
      // 如果上面的路径都失败，尝试使用相对路径导入（使用字符串拼接避免静态分析）
      if (!wasm) {
        try {
          console.log("尝试使用相对路径导入...");
          // 使用字符串拼接来避免 TypeScript 静态分析
          const wasmPath = '../wasm/' + 'petlovetauri_wasm.js';
          wasm = await import(/* @vite-ignore */ wasmPath);
          console.log("成功使用相对路径导入 WASM 模块");
        } catch (err: any) {
          console.log("相对路径导入也失败:", err?.message || err);
          lastError = err;
        }
      }
      
      if (!wasm) {
        const errorMsg = lastError?.message || String(lastError) || '未知错误';
        throw new Error(`无法从任何路径加载 WASM 模块。请确保已运行 'pnpm build:wasm:dev' 构建 WASM 模块。错误: ${errorMsg}`);
      }
      
      // 初始化 WASM（调用 init 函数）
      // wasm-pack 生成的模块通常有一个 default 导出，需要调用它来初始化
      if (wasm.default && typeof wasm.default === 'function') {
        await wasm.default();
        console.log("WASM 初始化成功 (使用 default)");
      } else if (wasm.init && typeof wasm.init === 'function') {
        await wasm.init();
        console.log("WASM 初始化成功 (使用 init)");
      } else if (wasm.default && typeof wasm.default === 'object' && wasm.default.default) {
        // 处理嵌套的 default 导出
        await wasm.default.default();
        console.log("WASM 初始化成功 (使用嵌套 default)");
      } else {
        console.warn("WASM 模块没有找到 init 函数，可能已经初始化或不需要初始化");
      }
      
      wasmModule.value = wasm;
      wasmLoaded.value = true;
      console.log("WASM 加载完成，可用函数:", Object.keys(wasm).filter(key => typeof wasm[key] === 'function'));
      return true;
    } catch (error: any) {
      console.error("WASM 加载失败:", error);
      wasmLoaded.value = false;
      wasmModule.value = null;
      
      // 提供更友好的错误信息
      if (error?.message?.includes('Failed to fetch') || error?.message?.includes('Cannot find module')) {
        console.error("提示: 请运行 'pnpm build:wasm:dev' 来构建 WASM 模块");
      }
      
      return false;
    }
  }

  // 组件挂载时检测环境
  onMounted(async () => {
    // 首先使用快速检测
    isTauriEnv.value = checkTauri();
    console.log("初始 Tauri 检测结果:", isTauriEnv.value);
    console.log("window 对象:", typeof window !== "undefined" ? "存在" : "不存在");
    if (typeof window !== "undefined") {
      console.log("__TAURI__ in window:", "__TAURI__" in window);
      console.log("__TAURI_INTERNALS__ in window:", "__TAURI_INTERNALS__" in window);
      const win = window as any;
      console.log("__TAURI_METADATA__:", win.__TAURI_METADATA__);
    }
    
    // 如果不在 Tauri 环境中，尝试加载 WASM
    if (!isTauriEnv.value) {
      console.log("不在 Tauri 环境中，尝试加载 WASM...");
      await loadWasm();
    }
    
    // 如果快速检测失败，尝试使用 API 检测
    if (!isTauriEnv.value) {
      setTimeout(async () => {
        const apiResult = await checkTauriWithAPI();
        if (apiResult) {
          isTauriEnv.value = true;
          console.log("通过 API 检测到 Tauri 环境");
        } else {
          // 再次尝试快速检测
          isTauriEnv.value = checkTauri();
          console.log("延迟检测结果:", isTauriEnv.value);
          
          // 如果仍然不在 Tauri 环境中，确保 WASM 已加载
          if (!isTauriEnv.value && !wasmLoaded.value) {
            await loadWasm();
          }
        }
      }, 200);
      
      // 再次延迟检测
      setTimeout(async () => {
        if (!isTauriEnv.value) {
          const apiResult = await checkTauriWithAPI();
          if (apiResult) {
            isTauriEnv.value = true;
            console.log("第二次通过 API 检测到 Tauri 环境");
          } else {
            isTauriEnv.value = checkTauri();
            console.log("第二次延迟检测结果:", isTauriEnv.value);
            
            // 如果仍然不在 Tauri 环境中，确保 WASM 已加载
            if (!isTauriEnv.value && !wasmLoaded.value) {
              await loadWasm();
            }
          }
        }
      }, 1000);
    }
  });
  
  async function greet() {
    if (isTauriEnv.value) {
      try {
        greetMsg.value = await invoke("greet", { name: name.value });
      } catch (error) {
        greetMsg.value = `错误: ${error}`;
      }
    } else {
      greetMsg.value = `Hello, ${name.value || "Guest"}! (Tauri 功能仅在桌面应用中可用)`;
    }
  }
  
  // Vue 前端：计算斐波那契数列（迭代版本）
  function calculateFibonacciVue(n: number): number {
    if (n === 0) return 0;
    if (n === 1) return 1;
    
    let a = 0;
    let b = 1;
    for (let i = 2; i <= n; i++) {
      const temp = a + b;
      a = b;
      b = temp;
    }
    return b;
  }
  
  // Vue 前端：计算质数数量（优化版本）
  function countPrimesVue(limit: number): number {
    if (limit < 2) return 0;
    
    let count = 1; // 2 是质数
    for (let num = 3; num <= limit; num += 2) {
      let isPrime = true;
      const sqrt = Math.sqrt(num);
      for (let i = 3; i <= sqrt; i += 2) {
        if (num % i === 0) {
          isPrime = false;
          break;
        }
      }
      if (isPrime) {
        count++;
      }
    }
    return count;
  }
  
  // Vue 前端：矩阵乘法
  function matrixMultiplyVue(size: number): void {
    // 创建两个矩阵
    const matrixA: number[][] = [];
    const matrixB: number[][] = [];
    
    for (let i = 0; i < size; i++) {
      matrixA[i] = [];
      matrixB[i] = [];
      for (let j = 0; j < size; j++) {
        matrixA[i][j] = ((i * size + j) % 100);
        matrixB[i][j] = ((i * size + j + 1) % 100);
      }
    }
    
    // 矩阵乘法
    const result: number[][] = [];
    for (let i = 0; i < size; i++) {
      result[i] = [];
      for (let j = 0; j < size; j++) {
        let sum = 0;
        for (let k = 0; k < size; k++) {
          sum += matrixA[i][k] * matrixB[k][j];
        }
        result[i][j] = sum;
      }
    }
  }
  
  // 测试 Vue 前端性能
  function testVuePerformance() {
    const input = parseInt(testInput.value);
    if (isNaN(input) || input < 0) {
      vueResult.value = "请输入有效的数字";
      return;
    }
  
    vueResult.value = "计算中...";
    vueTime.value = null;
  
    // 使用 setTimeout 确保 UI 更新
    setTimeout(() => {
      const start = performance.now();
      
      try {
        if (testType.value === "fibonacci") {
          if (input > 1000) {
            vueResult.value = "数字太大，建议使用质数或矩阵计算";
            return;
          }
          const result = calculateFibonacciVue(input);
          vueResult.value = `斐波那契数列第 ${input} 项: ${result}`;
        } else if (testType.value === "primes") {
          if (input > 10000000) {
            vueResult.value = "数字太大，可能导致长时间计算";
            return;
          }
          const result = countPrimesVue(input);
          vueResult.value = `1-${input} 范围内的质数数量: ${result}`;
        } else if (testType.value === "matrix") {
          if (input > 1000) {
            vueResult.value = "矩阵大小太大，可能导致内存不足";
            return;
          }
          matrixMultiplyVue(input);
          vueResult.value = `${input}x${input} 矩阵乘法完成`;
        }
        
        const end = performance.now();
        vueTime.value = end - start;
      } catch (error) {
        vueResult.value = `错误: ${error}`;
        vueTime.value = null;
      }
    }, 10);
  }
  
  // 测试 Rust 后端性能（支持 Tauri 和 WASM）
  async function testRustPerformance() {
    console.log("testRustPerformance 被调用");
    console.log("isTauriEnv.value:", isTauriEnv.value);
    console.log("wasmLoaded.value:", wasmLoaded.value);
    
    const input = parseInt(testInput.value);
    if (isNaN(input) || input < 0) {
      rustResult.value = "请输入有效的数字";
      return;
    }
  
    rustResult.value = "计算中...";
    rustTime.value = null;
  
    try {
      // 优先使用 Tauri（桌面应用）
      if (isTauriEnv.value) {
        console.log("使用 Tauri 调用 Rust 函数，类型:", testType.value, "输入:", input);
        
        if (testType.value === "fibonacci") {
          const result = await invoke<{ result: number; time_ms: number }>("calculate_fibonacci_rust", { n: input });
          console.log("Rust 返回结果:", result);
          rustResult.value = `斐波那契数列第 ${input} 项: ${result.result}`;
          rustTime.value = result.time_ms;
        } else if (testType.value === "primes") {
          const result = await invoke<{ count: number; time_ms: number }>("count_primes_rust", { limit: input });
          console.log("Rust 返回结果:", result);
          rustResult.value = `1-${input} 范围内的质数数量: ${result.count}`;
          rustTime.value = result.time_ms;
        } else if (testType.value === "matrix") {
          const result = await invoke<{ size: number; time_ms: number }>("matrix_multiply_rust", { size: input });
          console.log("Rust 返回结果:", result);
          rustResult.value = `${result.size}x${result.size} 矩阵乘法完成`;
          rustTime.value = result.time_ms;
        }
      } 
      // 如果不在 Tauri 环境中，尝试使用 WASM
      else if (wasmLoaded.value && wasmModule.value) {
        console.log("使用 WASM 调用 Rust 函数，类型:", testType.value, "输入:", input);
        console.log("WASM 模块可用函数:", Object.keys(wasmModule.value));
        
        let result: any;
        
        if (testType.value === "fibonacci") {
          if (!wasmModule.value.calculate_fibonacci_wasm) {
            throw new Error("WASM 函数 calculate_fibonacci_wasm 不存在");
          }
          result = wasmModule.value.calculate_fibonacci_wasm(input);
        } else if (testType.value === "primes") {
          if (!wasmModule.value.count_primes_wasm) {
            throw new Error("WASM 函数 count_primes_wasm 不存在");
          }
          result = wasmModule.value.count_primes_wasm(input);
        } else if (testType.value === "matrix") {
          if (!wasmModule.value.matrix_multiply_wasm) {
            throw new Error("WASM 函数 matrix_multiply_wasm 不存在");
          }
          result = wasmModule.value.matrix_multiply_wasm(input);
        } else {
          throw new Error("未知的测试类型");
        }
        
        console.log("WASM 原始返回结果:", result);
        
        // 处理返回值（可能是 Promise 或直接值）
        const data = await Promise.resolve(result);
        console.log("WASM 处理后的结果:", data);
        
        // WASM 函数返回 Result<JsValue, JsValue>，成功时返回对象
        if (data && typeof data === 'object') {
          if (testType.value === "fibonacci" && 'result' in data) {
            const resultData = data as { result: number; time_ms: number };
            console.log("WASM 返回结果:", resultData);
            rustResult.value = `斐波那契数列第 ${input} 项: ${resultData.result} (WASM)`;
            rustTime.value = resultData.time_ms;
          } else if (testType.value === "primes" && 'count' in data) {
            const resultData = data as { count: number; time_ms: number };
            console.log("WASM 返回结果:", resultData);
            rustResult.value = `1-${input} 范围内的质数数量: ${resultData.count} (WASM)`;
            rustTime.value = resultData.time_ms;
          } else if (testType.value === "matrix" && 'size' in data) {
            const resultData = data as { size: number; time_ms: number };
            console.log("WASM 返回结果:", resultData);
            rustResult.value = `${resultData.size}x${resultData.size} 矩阵乘法完成 (WASM)`;
            rustTime.value = resultData.time_ms;
          } else {
            throw new Error(`WASM 返回数据格式不正确: ${JSON.stringify(data)}`);
          }
        } else {
          // 错误情况
          const errorMsg = typeof data === 'string' ? data : String(data);
          throw new Error(`WASM 返回错误: ${errorMsg}`);
        }
      } 
      // 如果既不在 Tauri 环境中，也没有 WASM，显示提示
      else {
        // 尝试加载 WASM
        await loadWasm();
        
        if (wasmLoaded.value && wasmModule.value) {
          // 如果加载成功，重新调用
          await testRustPerformance();
        } else {
          rustResult.value = "Rust 功能不可用。请使用 'npm run tauri dev' 启动桌面应用，或运行 'pnpm build:wasm' 构建 WASM 模块。";
          rustTime.value = null;
        }
      }
    } catch (error: any) {
      console.error("Rust/WASM 调用错误:", error);
      rustResult.value = `错误: ${error?.toString() || String(error)}`;
      rustTime.value = null;
    }
  }
  
  // 同时测试两者
  async function testBoth() {
    testVuePerformance();
    await testRustPerformance();
  }
  
  // 计算性能提升百分比
  function getPerformanceImprovement(): string {
    if (vueTime.value === null || rustTime.value === null) {
      return "";
    }
    const improvement = ((vueTime.value - rustTime.value) / vueTime.value) * 100;
    return improvement > 0 
      ? `Rust 比 Vue 快 ${improvement.toFixed(2)}%`
      : `Vue 比 Rust 快 ${Math.abs(improvement).toFixed(2)}%`;
  }
  
  // 获取测试建议值
  function getTestSuggestion(): string {
    if (testType.value === "fibonacci") {
      return "建议: 100-500";
    } else if (testType.value === "primes") {
      return "建议: 100000-1000000 (能明显看出性能差异)";
    } else {
      return "建议: 200-500 (矩阵大小)";
    }
  }
  </script>
  
  <template>
    <main class="container">
      <h1>liam Welcome to Tauri + Vue</h1>
      
      <p v-if="!isTauriEnv" class="warning">
        ⚠️ 当前在浏览器中运行，Tauri Rust 功能不可用。
        <br>
        <span v-if="!wasmLoaded">正在尝试加载 WASM 模块...</span>
        <span v-else class="success-text">✓ WASM 模块已加载，可以使用 Rust 功能（通过 WASM）</span>
        <br><small>调试信息: isTauriEnv = {{ isTauriEnv }}, wasmLoaded = {{ wasmLoaded }}</small>
        <br><small v-if="!wasmLoaded">提示: 如果 WASM 未加载，请运行 <code>pnpm build:wasm</code> 构建 WASM 模块</small>
      </p>
      <p v-else class="success">
        ✓ 运行在 Tauri 桌面环境中
        <br><small>调试信息: isTauriEnv = {{ isTauriEnv }}</small>
      </p>
  
      <!-- 原有的 Greet 功能 -->
      <div class="section">
        <h2>Greet 功能</h2>
        <form class="row" @submit.prevent="greet">
          <input id="greet-input" v-model="name" placeholder="Enter a name..." />
          <button type="submit">Greet</button>
        </form>
        <p>{{ greetMsg }}</p>
      </div>
  
      <!-- 性能测试区域 -->
      <div class="section performance-section">
        <h2>🚀 性能测试：Vue vs Rust111</h2>
        
        <div class="test-controls">
          <div class="control-group">
            <label>
              <input type="radio" v-model="testType" value="fibonacci" />
              斐波那契数列
            </label>
            <label>
              <input type="radio" v-model="testType" value="primes" />
              质数计算 ⭐ (推荐)
            </label>
            <label>
              <input type="radio" v-model="testType" value="matrix" />
              矩阵乘法
            </label>
          </div>
          
          <div class="input-group">
            <label for="test-input">测试值:</label>
            <input 
              id="test-input" 
              v-model="testInput" 
              type="number" 
              min="0"
              :placeholder="getTestSuggestion()"
            />
            <small class="suggestion-text">{{ getTestSuggestion() }}</small>
          </div>
        </div>
  
        <div class="button-group">
          <button @click="testVuePerformance" class="btn-vue">
            🟢 测试 Vue (前端)
          </button>
          <button 
            @click="testRustPerformance" 
            class="btn-rust" 
            :disabled="!isTauriEnv && !wasmLoaded"
            @mousedown="() => console.log('Rust 按钮被点击，isTauriEnv:', isTauriEnv)"
          >
            🦀 测试 Rust (后端) {{ isTauriEnv ? '' : (wasmLoaded ? '(WASM)' : '(已禁用)') }}
          </button>
          <button @click="testBoth" class="btn-both" :disabled="!isTauriEnv && !wasmLoaded">
            ⚡ 同时测试两者
          </button>
        </div>
  
        <div class="results">
          <div class="result-card vue-card">
            <h3>Vue 前端结果</h3>
            <p class="result-text">{{ vueResult || "等待测试..." }}</p>
            <p v-if="vueTime !== null" class="time-text">
              执行时间: <strong>{{ vueTime.toFixed(2) }} ms</strong>
            </p>
          </div>
  
          <div class="result-card rust-card">
            <h3>Rust 后端结果</h3>
            <p class="result-text">{{ rustResult || (isTauriEnv ? "等待测试..." : (wasmLoaded ? "等待测试... (WASM)" : "需要 Tauri 环境或 WASM 模块")) }}</p>
            <p v-if="rustTime !== null" class="time-text">
              执行时间: <strong>{{ rustTime.toFixed(2) }} ms</strong>
            </p>
          </div>
        </div>
  
        <div v-if="vueTime !== null && rustTime !== null" class="comparison">
          <h3>📊 性能对比</h3>
          <p class="comparison-text">{{ getPerformanceImprovement() }}</p>
          <p class="ratio-text">
            Vue: {{ vueTime.toFixed(2) }}ms / Rust: {{ rustTime.toFixed(2) }}ms 
            = <strong>{{ (vueTime / rustTime).toFixed(2) }}x</strong>
          </p>
        </div>
      </div>
    </main>
  </template>
  
  <style scoped>
  .container {
    max-width: 1200px;
    margin: 0 auto;
    padding: 2rem;
  }
  
  .section {
    margin: 2rem 0;
    padding: 1.5rem;
    background: rgba(255, 255, 255, 0.1);
    border-radius: 12px;
    backdrop-filter: blur(10px);
  }
  
  .performance-section {
    background: linear-gradient(135deg, rgba(116, 123, 255, 0.1) 0%, rgba(36, 200, 219, 0.1) 100%);
  }
  
  .warning {
    color: #ff6b6b;
    background: rgba(255, 107, 107, 0.1);
    padding: 0.75rem;
    border-radius: 8px;
    font-size: 0.9em;
  }
  
  .success {
    color: #51cf66;
    background: rgba(81, 207, 102, 0.1);
    padding: 0.75rem;
    border-radius: 8px;
    font-size: 0.9em;
  }
  
  .success-text {
    color: #51cf66;
  }
  
  .test-controls {
    margin: 1.5rem 0;
  }
  
  .control-group {
    display: flex;
    gap: 1.5rem;
    justify-content: center;
    margin-bottom: 1rem;
    flex-wrap: wrap;
  }
  
  .control-group label {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    cursor: pointer;
  }
  
  .input-group {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.5rem;
  }
  
  .input-group label {
    font-weight: 500;
  }
  
  .input-group input {
    padding: 0.5rem 1rem;
    border-radius: 8px;
    border: 1px solid #ccc;
    font-size: 1em;
    width: 300px;
    text-align: center;
  }
  
  .suggestion-text {
    color: #646cff;
    font-size: 0.9em;
    font-weight: 500;
  }
  
  .input-group small {
    color: #666;
    font-size: 0.85em;
  }
  
  .button-group {
    display: flex;
    gap: 1rem;
    justify-content: center;
    flex-wrap: wrap;
    margin: 1.5rem 0;
  }
  
  .btn-vue, .btn-rust, .btn-both {
    padding: 0.75rem 1.5rem;
    font-size: 1em;
    font-weight: 600;
    border: none;
    border-radius: 8px;
    cursor: pointer;
    transition: all 0.3s;
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.15);
  }
  
  .btn-vue {
    background: linear-gradient(135deg, #42b983 0%, #35a372 100%);
    color: white;
  }
  
  .btn-vue:hover:not(:disabled) {
    transform: translateY(-2px);
    box-shadow: 0 4px 12px rgba(66, 185, 131, 0.4);
  }
  
  .btn-rust {
    background: linear-gradient(135deg, #ce422b 0%, #a8321f 100%);
    color: white;
  }
  
  .btn-rust:hover:not(:disabled) {
    transform: translateY(-2px);
    box-shadow: 0 4px 12px rgba(206, 66, 43, 0.4);
  }
  
  .btn-both {
    background: linear-gradient(135deg, #646cff 0%, #535bf2 100%);
    color: white;
  }
  
  .btn-both:hover:not(:disabled) {
    transform: translateY(-2px);
    box-shadow: 0 4px 12px rgba(100, 108, 255, 0.4);
  }
  
  button:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
  
  .results {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 1.5rem;
    margin: 2rem 0;
  }
  
  .result-card {
    padding: 1.5rem;
    border-radius: 12px;
    border: 2px solid;
    min-height: 150px;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
  }
  
  .vue-card {
    background: rgba(66, 185, 131, 0.1);
    border-color: #42b983;
  }
  
  .rust-card {
    background: rgba(206, 66, 43, 0.1);
    border-color: #ce422b;
  }
  
  .result-card h3 {
    margin: 0 0 1rem 0;
    font-size: 1.2em;
  }
  
  .result-text {
    flex: 1;
    font-size: 0.95em;
    word-break: break-word;
  }
  
  .time-text {
    margin-top: 1rem;
    padding-top: 1rem;
    border-top: 1px solid rgba(0, 0, 0, 0.1);
    font-size: 1.1em;
  }
  
  .time-text strong {
    color: #646cff;
    font-size: 1.2em;
  }
  
  .comparison {
    margin-top: 2rem;
    padding: 1.5rem;
    background: rgba(100, 108, 255, 0.1);
    border-radius: 12px;
    text-align: center;
  }
  
  .comparison h3 {
    margin: 0 0 1rem 0;
  }
  
  .comparison-text {
    font-size: 1.3em;
    font-weight: 600;
    color: #646cff;
    margin: 0.5rem 0;
  }
  
  .ratio-text {
    font-size: 1.1em;
    color: #666;
    margin-top: 0.5rem;
  }
  
  .ratio-text strong {
    color: #646cff;
    font-size: 1.2em;
  }
  
  .row {
    display: flex;
    justify-content: center;
    gap: 0.5rem;
    margin: 1rem 0;
  }
  
  input, button {
    border-radius: 8px;
    border: 1px solid transparent;
    padding: 0.6em 1.2em;
    font-size: 1em;
    font-weight: 500;
    font-family: inherit;
  }
  
  input {
    color: #0f0f0f;
    background-color: #ffffff;
    border: 1px solid #ccc;
  }
  
  @media (prefers-color-scheme: dark) {
    .section {
      background: rgba(255, 255, 255, 0.05);
    }
    
    .result-card {
      background: rgba(255, 255, 255, 0.05);
    }
    
    .time-text {
      border-top-color: rgba(255, 255, 255, 0.1);
    }
    
    input {
      color: #f6f6f6;
      background-color: #0f0f0f98;
      border-color: #333;
    }
  }
  
  @media (max-width: 768px) {
    .results {
      grid-template-columns: 1fr;
    }
    
    .button-group {
      flex-direction: column;
    }
    
    .btn-vue, .btn-rust, .btn-both {
      width: 100%;
    }
  }
  </style>
  
  <style>
  :root {
    font-family: Inter, Avenir, Helvetica, Arial, sans-serif;
    font-size: 16px;
    line-height: 24px;
    font-weight: 400;
    color: #0f0f0f;
    background-color: #f6f6f6;
    font-synthesis: none;
    text-rendering: optimizeLegibility;
    -webkit-font-smoothing: antialiased;
    -moz-osx-font-smoothing: grayscale;
    -webkit-text-size-adjust: 100%;
  }
  
  h1, h2, h3 {
    text-align: center;
  }
  
  @media (prefers-color-scheme: dark) {
    :root {
      color: #f6f6f6;
      background-color: #2f2f2f;
    }
  }
  </style>