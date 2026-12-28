// Day 7: Internet Protocol Version 7
//
// Split each address into the parts outside and inside square brackets, then look for the short
// patterns in each.
#include <algorithm>
#include <set>
#include <vector>

#include "advent.h"
#include "days/days.h"

namespace advent::day07 {
namespace {

struct Address {
    std::vector<std::string_view> supernets;  // Outside brackets.
    std::vector<std::string_view> hypernets;  // Inside brackets.
};

Address parse(std::string_view line) {
    Address address;
    bool inside = false;
    while (true) {
        const std::size_t end = line.find(inside ? ']' : '[');
        (inside ? address.hypernets : address.supernets).push_back(line.substr(0, end));
        if (end == std::string_view::npos) {
            return address;
        }
        line.remove_prefix(end + 1);
        inside = !inside;
    }
}

/// Whether `text` has a pair of different characters followed by its reverse, such as `abba`.
bool has_abba(std::string_view text) {
    for (std::size_t i = 0; i + 3 < text.size(); ++i) {
        if (text[i] != text[i + 1] && text[i] == text[i + 3] && text[i + 1] == text[i + 2]) {
            return true;
        }
    }
    return false;
}

/// Every sequence such as `aba` in the parts.
std::set<std::string> find_abas(const std::vector<std::string_view>& parts) {
    std::set<std::string> abas;
    for (const std::string_view text : parts) {
        for (std::size_t i = 0; i + 2 < text.size(); ++i) {
            if (text[i] != text[i + 1] && text[i] == text[i + 2]) {
                abas.emplace(text.substr(i, 3));
            }
        }
    }
    return abas;
}

bool supports_tls(const Address& address) {
    return std::ranges::any_of(address.supernets, has_abba) &&
           std::ranges::none_of(address.hypernets, has_abba);
}

/// An `aba` outside the brackets needs a matching `bab` inside them.
bool supports_ssl(const Address& address) {
    const std::set<std::string> babs = find_abas(address.hypernets);
    return std::ranges::any_of(find_abas(address.supernets), [&](const std::string& aba) {
        return babs.contains({aba[1], aba[0], aba[1]});
    });
}

Answer count(std::string_view input, bool (*supported)(const Address&)) {
    return std::to_string(std::ranges::count_if(
        lines(input), [&](std::string_view line) { return supported(parse(line)); }));
}

}  // namespace

Answer part1(std::string_view input) {
    return count(input, supports_tls);
}

Answer part2(std::string_view input) {
    return count(input, supports_ssl);
}

}  // namespace advent::day07
