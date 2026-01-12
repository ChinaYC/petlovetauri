// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use serde::{Deserialize, Serialize};

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

// 性能测试结果结构
#[derive(Serialize, Deserialize)]
struct PerformanceResult {
    result: u64,
    time_ms: f64,
}

// 质数计算结果
#[derive(Serialize, Deserialize)] struct PrimeResult {
    count: u32,
    time_ms: f64,
}

// 矩阵乘法结果
#[derive(Serialize, Deserialize)]
struct MatrixResult {
    size: usize,
    time_ms: f64,
}

// 性能测试：计算斐波那契数列（迭代版本，支持更大的数字）
#[tauri::command]
fn calculate_fibonacci_rust(n: u32) -> Result<PerformanceResult, String> {
    if n > 1000 {
        return Err("数字太大，建议使用质数计算测试".to_string());
    }
    
    let start = std::time::Instant::now();
    
    let result = if n == 0 {
        0
    } else if n == 1 {
        1
    } else {
        // 使用 u128 支持更大的数字
        let mut a: u128 = 0;
        let mut b: u128 = 1;
        for _ in 2..=n {
            let temp = a + b;
            a = b;
            b = temp;
        }
        // 转换为 u64（如果太大则截断）
        b.min(u64::MAX as u128) as u64
    };
    
    let duration = start.elapsed();
    let duration_ms = duration.as_secs_f64() * 1000.0;
    
    Ok(PerformanceResult {
        result,
        time_ms: duration_ms,
    })
}

// 性能测试：计算质数数量（更重的计算任务，支持大数字）
#[tauri::command]
fn count_primes_rust(limit: u32) -> Result<PrimeResult, String> {
    if limit > 10_000_000 {
        return Err("数字太大，可能导致长时间计算".to_string());
    }
    
    let start = std::time::Instant::now();
    
    let mut count = 0;
    // 使用更高效的算法
    if limit >= 2 {
        count = 1; // 2 是质数
        for num in (3..=limit).step_by(2) {
            let mut is_prime = true;
            let sqrt = (num as f64).sqrt() as u32;
            for i in (3..=sqrt).step_by(2) {
                if num % i == 0 {
                    is_prime = false;
                    break;
                }
            }
            if is_prime {
                count += 1;
            }
        }
    }
    
    let duration = start.elapsed();
    let duration_ms = duration.as_secs_f64() * 1000.0;
    
    Ok(PrimeResult {
        count,
        time_ms: duration_ms,
    })
}

// 性能测试：矩阵乘法（计算密集型任务）
#[tauri::command]
fn matrix_multiply_rust(size: usize) -> Result<MatrixResult, String> {
    if size > 1000 {
        return Err("矩阵大小太大，可能导致内存不足".to_string());
    }
    
    let start = std::time::Instant::now();
    
    // 创建两个随机矩阵
    let mut matrix_a = vec![vec![1.0; size]; size];
    let mut matrix_b = vec![vec![1.0; size]; size];
    
    // 初始化矩阵（使用简单模式避免随机数依赖）
    for i in 0..size {
        for j in 0..size {
            matrix_a[i][j] = ((i * size + j) % 100) as f64;
            matrix_b[i][j] = ((i * size + j + 1) % 100) as f64;
        }
    }
    
    // 矩阵乘法
    let mut result = vec![vec![0.0; size]; size];
    for i in 0..size {
        for j in 0..size {
            let mut sum = 0.0;
            for k in 0..size {
                sum += matrix_a[i][k] * matrix_b[k][j];
            }
            result[i][j] = sum;
        }
    }
    
    let duration = start.elapsed();
    let duration_ms = duration.as_secs_f64() * 1000.0;
    
    Ok(MatrixResult {
        size,
        time_ms: duration_ms,
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            calculate_fibonacci_rust,
            count_primes_rust,
            matrix_multiply_rust
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}