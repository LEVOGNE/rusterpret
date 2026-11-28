import time


class Fib:
    @staticmethod
    def of(n):
        return n if n < 2 else Fib.of(n - 1) + Fib.of(n - 2)

    @staticmethod
    def measure():
        for _ in range(3):
            started = time.perf_counter()
            Fib.of(27)
            print("python fib(27):", round((time.perf_counter() - started) * 1000, 1), "ms")


Fib.measure()
