

#include <cstddef>
#include <cstdint>
#include <iostream>
#include <numeric>
#include <optional>
#include <queue>
#include <unordered_map>
#include <utility>
#include <vector>

// no part 1 cause I did a stupid

constexpr uint32_t top_n = 3;

auto main() -> int {
    std::unordered_map<uint32_t, uint32_t> freqs;

    std::string input;
    while (std::cin >> input) {
        auto n = std::stoi(input);
        freqs[n] += 1;
    }

    std::priority_queue<std::pair<uint32_t, uint32_t>, std::vector<std::pair<uint32_t, uint32_t>>, std::less<>> freq_pq;

    for (auto [k, v] : freqs) {
        freq_pq.emplace(v, k);
        if (freq_pq.size() > top_n) {
            freq_pq.pop();
        }
    }

    auto total = 1;
    while (!freq_pq.empty()) {
        total *= freq_pq.top().second;
        freq_pq.pop();
    }
    std::cout << "result: " << total << '\n';
}
