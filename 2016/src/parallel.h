// Spreads independent work over the processor's cores.
#pragma once

#include <algorithm>
#include <atomic>
#include <cstddef>
#include <future>
#include <thread>
#include <type_traits>
#include <vector>

namespace advent {

/// The results of `work(0)` to `work(count - 1)`, in that order. The calls run on several threads
/// at once, so `work` must not change anything shared.
template <typename Work>
auto parallel_map(std::size_t count, const Work& work) {
    std::vector<std::invoke_result_t<const Work&, std::size_t>> results(count);
    std::atomic<std::size_t> next = 0;
    const auto run = [&] {
        for (std::size_t i = next++; i < count; i = next++) {
            results[i] = work(i);
        }
    };

    std::vector<std::future<void>> workers;
    const unsigned threads = std::max(1U, std::thread::hardware_concurrency());
    workers.reserve(threads);
    for (unsigned i = 0; i < threads; ++i) {
        workers.push_back(std::async(std::launch::async, run));
    }
    for (std::future<void>& worker : workers) {
        worker.get();
    }
    return results;
}

}  // namespace advent
