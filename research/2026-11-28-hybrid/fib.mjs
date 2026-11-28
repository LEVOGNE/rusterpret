class Fib {
  static of(n) {
    return n < 2 ? n : Fib.of(n - 1) + Fib.of(n - 2);
  }

  static measure() {
    for (let round = 0; round < 3; round += 1) {
      const started = process.hrtime.bigint();
      Fib.of(27);
      console.log("node fib(27):", Number(process.hrtime.bigint() - started) / 1e6, "ms");
    }
  }
}

Fib.measure();
