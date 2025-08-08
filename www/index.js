import init, { greet, fibonacci, Calculator } from './rust_lib.js';

async function run() {
  await init(); // 初始化 WASM

  document.getElementById('greet').onclick = () => {
    const name = document.getElementById('name').value;
    const result = greet(name);
    alert(result);
  };

  document.getElementById('calc').onclick = () => {
    const n = parseInt(document.getElementById('n').value);
    const start = performance.now();
    const fib = fibonacci(n);
    const time = (performance.now() - start).toFixed(2);
    document.getElementById('result').textContent =
      `Fib(${n}) = ${fib} (took ${time}ms)`;
  };

  document.getElementById('calc_obj').onclick = () => {
    const calc = new Calculator();
    calc.add(10.5);
    calc.add(20.3);
    const value = calc.get_value();
    document.getElementById('calc_result').textContent =
      `Calculator result: ${value}`;
    calc.free(); // 重要：释放 WASM 端对象
  };
}

run().catch(console.error);