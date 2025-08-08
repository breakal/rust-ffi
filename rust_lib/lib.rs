use wasm_bindgen::prelude::*;

// 启用 wasm_bindgen
#[wasm_bindgen]
extern "C" {
    // 可选：调用 JS 的 console.log
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

#[wasm_bindgen]
pub fn greet(name: &str) -> String {
    let output = format!("Hello from Rust, {}!", name);
    log(&output); // 输出到浏览器控制台
    output
}

// 数学计算示例
#[wasm_bindgen]
pub fn fibonacci(n: u32) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

// 导出类（高级功能）
#[wasm_bindgen]
pub struct Calculator {
    value: f64,
}

#[wasm_bindgen]
impl Calculator {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Calculator {
        Calculator { value: 0.0 }
    }

    #[wasm_bindgen]
    pub fn add(&mut self, x: f64) {
        self.value += x;
    }

    #[wasm_bindgen]
    pub fn get_value(&self) -> f64 {
        self.value
    }
}