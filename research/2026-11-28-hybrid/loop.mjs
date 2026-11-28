class Loop {
  static sum(n) {
    let index = 0;
    let total = 0;
    while (index < n) {
      total += 3;
      index += 1;
    }
    return total;
  }

  static measure() {
    const samples = [];
    for (let round = 0; round < 9; round += 1) {
      const started = process.hrtime.bigint();
      if (Loop.sum(1000000) !== 3000000) {
        throw new Error("wrong sum");
      }
      samples.push(Number(process.hrtime.bigint() - started) / 1e6);
    }
    samples.sort((a, b) => a - b);
    console.log("node sum loop 1,000,000:", samples[Math.floor(samples.length / 2)].toFixed(3), "ms");
  }
}

Loop.measure();
