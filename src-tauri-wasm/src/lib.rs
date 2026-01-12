// WebAssembly 版本的 Rust 函数
// 这个文件包含可以在浏览器中运行的 Rust 代码（通过 WASM）

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

// 性能测试结果结构
#[derive(Serialize, Deserialize)]
pub struct PerformanceResult {
    pub result: u64,
    pub time_ms: f64,
}

// 质数计算结果
#[derive(Serialize, Deserialize)]
pub struct PrimeResult {
    pub count: u32,
    pub time_ms: f64,
}

// 矩阵乘法结果
#[derive(Serialize, Deserialize)]
pub struct MatrixResult {
    pub size: usize,
    pub time_ms: f64,
}

// 性能测试：计算斐波那契数列
#[wasm_bindgen]
pub fn calculate_fibonacci_wasm(n: u32) -> Result<JsValue, JsValue> {
    if n > 1000 {
        return Err(JsValue::from_str("数字太大，建议使用质数计算测试"));
    }
    
    let start = js_sys::Date::now();
    
    let result = if n == 0 {
        0
    } else if n == 1 {
        1
    } else {
        let mut a: u128 = 0;
        let mut b: u128 = 1;
        for _ in 2..=n {
            let temp = a + b;
            a = b;
            b = temp;
        }
        b.min(u64::MAX as u128) as u64
    };
    
    let duration = js_sys::Date::now() - start;
    
    let performance_result = PerformanceResult {
        result,
        time_ms: duration,
    };
    
    serde_wasm_bindgen::to_value(&performance_result).map_err(|e| JsValue::from_str(&format!("序列化错误: {:?}", e)))
}

// 性能测试：计算质数数量
#[wasm_bindgen]
pub fn count_primes_wasm(limit: u32) -> Result<JsValue, JsValue> {
    if limit > 10_000_000 {
        return Err(JsValue::from_str("数字太大，可能导致长时间计算"));
    }
    
    let start = js_sys::Date::now();
    
    let mut count = 0;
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
    
    let duration = js_sys::Date::now() - start;
    
    let prime_result = PrimeResult {
        count,
        time_ms: duration,
    };
    
    serde_wasm_bindgen::to_value(&prime_result).map_err(|e| JsValue::from_str(&format!("序列化错误: {:?}", e)))
}

// 性能测试：矩阵乘法
#[wasm_bindgen]
pub fn matrix_multiply_wasm(size: usize) -> Result<JsValue, JsValue> {
    if size > 1000 {
        return Err(JsValue::from_str("矩阵大小太大，可能导致内存不足"));
    }
    
    let start = js_sys::Date::now();
    
    // 创建两个矩阵
    let mut matrix_a = vec![vec![1.0; size]; size];
    let mut matrix_b = vec![vec![1.0; size]; size];
    
    // 初始化矩阵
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
    
    let duration = js_sys::Date::now() - start;
    
    let matrix_result = MatrixResult {
        size,
        time_ms: duration,
    };
    
    serde_wasm_bindgen::to_value(&matrix_result).map_err(|e| JsValue::from_str(&format!("序列化错误: {:?}", e)))
}
