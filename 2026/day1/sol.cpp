

#include <cstddef>
#include <cstdint>
#include <iostream>
#include <queue>
#include <unordered_map>
#include <utility>
#include <vector>

// no part 1 cause I did a stupid

constexpr uint32_t top_n = 3;

// top of the pq stores the most extreme of the value we don't want. I.e, a max
// pq would get rid of the highest id
template <typename Comp>
auto find_top_n() -> uint32_t {
    std::unordered_map<uint32_t, uint32_t> freqs;

    std::string input;
    while (std::cin >> input) {
        auto n = std::stoi(input);
        freqs[n] += 1;
    }

    std::priority_queue<std::pair<uint32_t, uint32_t>, std::vector<std::pair<uint32_t, uint32_t>>, Comp> freq_pq;

    for (auto [k, v] : freqs) {
        freq_pq.emplace(v, k);
        if (freq_pq.size() > top_n) {
            freq_pq.pop();
        }
    }

    auto total = 1;
    while (!freq_pq.empty()) {
        std::cout << freq_pq.top().first << ' ' << freq_pq.top().second << '\n';
        total *= freq_pq.top().second;
        freq_pq.pop();
    }

    return total;
}


auto main() -> int {
    std::cout << "part 1:" << find_top_n<std::greater<>>();
    std::cout << "part 2:" << find_top_n<std::less<>>();
}
