import time


class Loop:
    @staticmethod
    def sum(n):
        index = 0
        total = 0
        while index < n:
            total += 3
            index += 1
        return total

    @staticmethod
    def measure():
        samples = []
        for _ in range(9):
            started = time.perf_counter()
            assert Loop.sum(1_000_000) == 3_000_000
            samples.append((time.perf_counter() - started) * 1000)
        samples.sort()
        print("python sum loop 1,000,000:", round(samples[len(samples) // 2], 2), "ms")


Loop.measure()
