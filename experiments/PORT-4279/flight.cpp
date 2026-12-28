#include <algorithm>
#include <array>
#include <cassert>
#include <charconv>
#include <chrono>
#include <cstdint>
#include <iomanip>
#include <iostream>
#include <limits>
#include <optional>
#include <random>
#include <sstream>
#include <stdexcept>
#include <string>
#include <string_view>
#include <vector>

using U = std::uint64_t;
using Frame = std::size_t;
constexpr Frame hour = 240 * 3600, recent = 120, block_size = 256;
struct Row {
    U ns{}, entities{};
    bool operator==(const Row&) const = default;
};
struct Hit {
    Frame frame{};
    Row row{};
    bool operator==(const Hit&) const = default;
};
struct Report {
    Frame count{};
    Hit first{}, peak{};
    bool operator==(const Report&) const = default;
};
struct Query { Frame lo, hi; U budget; }; // [lo,hi), measured ns >= budget
using Result = std::optional<Report>; // missing coverage is not "no hitches"

void combine(Report& r, Frame count, Hit first, Hit peak) {
    if (!r.count) r.first = first;
    if (!r.count || peak.row.ns > r.peak.row.ns) r.peak = peak;
    r.count += count;
}

template<class Read>
void scan(Report& r, Frame lo, Frame hi, U budget, Read row) {
    for (Frame i = lo; i < hi; ++i) {
        Row v = row(i);
        if (v.ns && v.ns >= budget) combine(r, 1, {i, v}, {i, v});
    }
}

struct Recent {
    std::array<Row, recent> rows{};
    Frame end{};
    void add(Row r) { rows[end++ % recent] = r; }
    Result ask(Query q) const {
        if (q.lo > q.hi || q.hi > end || q.lo < end - std::min(end, recent)) return {};
        Report r;
        scan(r, q.lo, q.hi, q.budget, [&](Frame i) { return rows[i % recent]; });
        return r;
    }
    Frame bytes() const { return sizeof(rows); }
};

class Replay {
    std::vector<Row> rows;
    Frame limit;
public:
    explicit Replay(Frame cap) : limit(cap) { rows.reserve(cap); }
    void add(Row r) {
        if (size() == limit) throw std::length_error("capture is full");
        rows.push_back(r);
    }
    Row operator[](Frame i) const { return rows[i]; }
    Frame size() const { return rows.size(); }
    Frame bytes() const { return rows.capacity() * sizeof(Row); }
    Result ask(Query q) const {
        if (q.lo > q.hi || q.hi > size()) return {};
        Report r;
        scan(r, q.lo, q.hi, q.budget, [&](Frame i) { return rows[i]; });
        return r;
    }
};

class Indexed {
    struct Block {
        U min = std::numeric_limits<U>::max(), max{};
        Frame valid{}, first{}, peak{};
        void add(Frame i, U ns) {
            if (!ns) return;
            if (!valid++) first = i;
            min = std::min(min, ns);
            if (ns > max) { max = ns; peak = i; }
        }
    };
    Replay rows;
    std::vector<Block> blocks;
    Block pending;
public:
    explicit Indexed(Frame cap) : rows(cap) { blocks.reserve(cap / block_size); }
    void add(Row r) {
        Frame i = rows.size();
        rows.add(r);
        pending.add(i, r.ns);
        if ((i + 1) % block_size == 0) {
            blocks.push_back(pending);
            pending = Block{};
        }
    }
    Frame bytes() const {
        return rows.bytes() + blocks.capacity() * sizeof(Block) + sizeof(pending);
    }
    Result ask(Query q) const {
        if (q.lo > q.hi || q.hi > rows.size()) return {};
        Report r;
        auto read = [&](Frame i) { return rows[i]; };
        for (Frame i = q.lo; i < q.hi;) {
            Frame end = std::min(q.hi, i + block_size - i % block_size);
            if (i % block_size == 0 && end - i == block_size) {
                const Block& b = blocks[i / block_size];
                if (!b.valid || b.max < q.budget) { i = end; continue; }
                if (b.min >= q.budget) {
                    combine(r, b.valid, {b.first, read(b.first)}, {b.peak, read(b.peak)});
                    i = end;
                    continue;
                }
            }
            scan(r, i, end, q.budget, read);
            i = end;
        }
        return r;
    }
};

void print(std::string_view label, Result r) {
    std::cout << label << ": ";
    if (!r) std::cout << "range not retained";
    else if (!r->count) std::cout << "0 hitches";
    else std::cout << r->count << " hitch(es); first frame " << r->first.frame
                   << "; peak frame " << r->peak.frame << " (" << r->peak.row.ns
                   << " ns, " << r->peak.row.entities << " entities)";
    std::cout << '\n';
}

void demo() {
    Replay flat(1024);
    Indexed indexed(1024), control(1024);
    Recent old;
    for (Frame i = 0; i < 1024; ++i) {
        Row quiet{i == 510 ? 0UL : 4'000'000UL, i};
        Row sample = i == 511 ? Row{63'000'000, 8'192} : quiet;
        flat.add(sample); indexed.add(sample); control.add(quiet); old.add(sample);
    }
    Query q{256, 768, 16'000'000};
    assert(flat.ask(q) == indexed.ask(q));
    std::cout << "Frames [256,768), budget >= 16000000 ns\n";
    print("120-frame history", old.ask(q));
    print("extended history / scan", flat.ask(q));
    print("indexed capture", indexed.ask(q));
    print("control (hitch removed)", control.ask(q));
}

void tests() {
    constexpr Frame n = 3 * block_size + 19;
    Replay flat(n);
    Indexed fast(n);
    Recent old;
    for (Frame i = 0; i < n; ++i) {
        // All missing, all hot with gaps, mixed with an equal peak in another block.
        Row row{0, i * 5};
        if (i >= 256 && i < 512 && i % 7) row.ns = 30;
        if (i == 512 || i == 514 || i == 770) row.ns = 31;
        flat.add(row); fast.add(row); old.add(row);
        assert(flat.ask({0, i + 1, 30}) == fast.ask({0, i + 1, 30}));
    }
    assert(fast.ask({0, 256, 0}) == Report{});
    assert(fast.ask({30, 30, 30}) == Report{});
    assert(!fast.ask({0, n + 1, 4}) && !fast.ask({42, 41, 4}));
    assert(!old.ask({0, n, 30}) && !old.ask({n - recent - 1, n, 30}));
    assert(old.ask({n - recent, n, 30}) == fast.ask({n - recent, n, 30}));
    const Report known{219 + 3, {256, {30, 1280}}, {512, {31, 2560}}};
    assert(fast.ask({0, n, 30}) == known);
    assert(fast.ask({0, n, 31})->count == 3);
    assert(fast.ask({0, n, 32}) == Report{});
    try { fast.add({30, 0}); assert(false); }
    catch (const std::length_error&) {}
    assert(fast.ask({0, n, 30}) == known);

    std::mt19937_64 rng(4279);
    for (Frame trial = 0; trial < 24; ++trial) {
        Replay brute(n);
        Indexed candidate(n);
        Recent ring;
        for (Frame i = 0; i < n; ++i) {
            Row row{rng() % 64, rng()};
            brute.add(row); candidate.add(row); ring.add(row);
        }
        for (Frame i = 0; i < 512; ++i) {
            Frame a = rng() % (n + 1), b = rng() % (n + 1);
            Query q{std::min(a, b), std::max(a, b), rng() % 66};
            assert(brute.ask(q) == candidate.ask(q));
            if (q.lo >= n - recent) assert(ring.ask(q) == candidate.ask(q));
        }
    }
    std::cout << "PASS: hand oracle, 787 live prefixes, and 12288 randomized queries\n";
}

using Clock = std::chrono::steady_clock;
double elapsed(Clock::time_point start) {
    return std::chrono::duration<double, std::nano>(Clock::now() - start).count();
}
double percentile(std::vector<double> timings, Frame percent) {
    std::sort(timings.begin(), timings.end());
    return timings[(timings.size() * percent + 99) / 100 - 1];
}
template<class T>
double ingest(T& s, const std::vector<Row>& rows) {
    auto start = Clock::now();
    for (Row v : rows) s.add(v);
    return elapsed(start) / static_cast<double>(rows.size());
}
template<class T>
Result timed(const T& s, Query q, std::vector<double>& times) {
    auto start = Clock::now();
    auto r = s.ask(q);
    times.push_back(elapsed(start));
    return r;
}

void bench(bool adverse) {
    std::mt19937_64 rng(4279);
    std::vector<Row> input;
    input.reserve(hour);
    for (Frame i = 0; i < hour; ++i) {
        U noise = rng();
        U ns = adverse ? (noise % 2 ? 33'000'000 : 4'000'000) + noise % 500'000
                       : 3'900'000 + noise % 500'000;
        if (!adverse && (i % 6131 == 800 || i % 190001 < 100)) ns += 33'000'000;
        if (i % 1021 == 0) ns = 0;
        input.push_back({ns, 2000 + (rng() % 500)});
    }
    std::array<std::vector<double>, 3> writes, long_read, short_read;
    Frame bytes[3]{};
    for (Frame rep = 0; rep < 7; ++rep) {
        Recent old;
        Replay flat(hour);
        Indexed fast(hour);
        // Rotate trial order; reserve before timing, but page touches are timed.
        for (Frame j = 0; j < 3; ++j) {
            switch ((rep + j) % 3) {
            case 0: writes[0].push_back(ingest(old, input)); break;
            case 1: writes[1].push_back(ingest(flat, input)); break;
            case 2: writes[2].push_back(ingest(fast, input)); break;
            }
        }
        if (rep != 6) continue;
        bytes[0] = old.bytes(); bytes[1] = flat.bytes(); bytes[2] = fast.bytes();
        for (Frame i = 0; i < 201; ++i) {
            Frame width = i ? hour / 4 + rng() % (3 * hour / 4 + 1) : hour;
            Frame lo = rng() % (hour - width + 1);
            Query q{lo, lo + width, 8'000'000 + rng() % 16'000'001};
            assert(!old.ask(q));
            Result a, b;
            if (i % 2) {
                a = timed(flat, q, long_read[1]); b = timed(fast, q, long_read[2]);
            } else {
                b = timed(fast, q, long_read[2]); a = timed(flat, q, long_read[1]);
            }
            assert(a && a == b);
            Query tail{hour - 120 + i % 25, hour, q.budget};
            const auto r = timed(old, tail, short_read[0]);
            const auto f = timed(flat, tail, short_read[1]);
            assert(r == f && timed(fast, tail, short_read[2]) == f);
        }
    }
    const char* names[]{"recent", "scan", "indexed"};
    for (Frame j = 0; j < 3; ++j) {
        std::cout << (adverse ? "dense" : "sparse") << ',' << names[j] << ',' << bytes[j]
                  << ',' << std::fixed << std::setprecision(2) << percentile(writes[j], 50)
                  << ',' << percentile(short_read[j], 95) / 1000.0 << ',';
        if (j) std::cout << percentile(long_read[j], 50) / 1000.0 << ','
                         << percentile(long_read[j], 95) / 1000.0;
        else std::cout << "unavailable,unavailable";
        std::cout << '\n';
    }
}

U integer(std::string_view s) {
    U v{};
    auto [p, error] = std::from_chars(s.data(), s.data() + s.size(), v);
    if (error != std::errc{} || p != s.data() + s.size())
        throw std::invalid_argument("expected an unsigned integer");
    return v;
}

int main(int argc, char** argv) try {
    std::string_view mode = argc > 1 ? argv[1] : "";
    if (argc == 2 && mode == "test") tests();
    else if (argc == 2 && mode == "demo") demo();
    else if (argc == 2 && mode == "bench") { bench(false); bench(true); }
    else if (argc == 5 && mode == "replay") {
        U lo = integer(argv[2]), hi = integer(argv[3]), budget = integer(argv[4]);
        if (lo > hi || hi > hour) throw std::invalid_argument("invalid frame interval");
        Replay flat(hour);
        Indexed fast(hour);
        Recent old;
        std::string line;
        while (std::getline(std::cin, line)) {
            std::istringstream in(line);
            std::string ns, entities, extra;
            if (!(in >> ns >> entities) || in >> extra)
                throw std::invalid_argument("expected two unsigned integers per line");
            Row r{integer(ns), integer(entities)};
            flat.add(r); fast.add(r); old.add(r);
        }
        if (std::cin.bad()) throw std::runtime_error("input read failed");
        Query q{static_cast<Frame>(lo), static_cast<Frame>(hi), budget};
        const auto result = fast.ask(q);
        if (result != flat.ask(q)) throw std::logic_error("scan/index disagreement");
        print("120-frame history", old.ask(q));
        print("extended history / scan", flat.ask(q));
        print("indexed capture", result);
        return result ? 0 : 2;
    } else throw std::invalid_argument("use test | demo | bench | replay LO HI BUDGET_NS");
} catch (const std::exception& e) {
    std::cerr << "flight: " << e.what() << '\n';
    return 2;
}
