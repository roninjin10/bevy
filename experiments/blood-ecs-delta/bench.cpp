#include <algorithm>
#include <array>
#include <bit>
#include <chrono>
#include <cstdint>
#include <iomanip>
#include <iostream>
#include <stdexcept>
#include <string_view>
#include <tuple>
#include <vector>

using U = uint32_t;
using L = uint64_t;
constexpr U P=1, V=2, F=4, D=8, block=64;
enum Mode { Scan, Blocks, Journal };
constexpr const char* names[] = {"scan", "blocks", "journal"};
bool visible(U m) { return (m & (P|V|F|D)) == (P|V); }
void require(bool x) { if (!x) throw std::runtime_error("check failed"); }

struct Id { U slot, gen; bool operator==(const Id&) const = default; };
struct Delta { Id id; U position; bool operator==(const Delta&) const = default; };
struct Cell { U tick=0, value=0; };
struct Slot { U gen=0, row=0; int group=-1; };
struct Group { U mask; std::vector<Id> rows; std::vector<U> high; };
struct Entry { Id id; U tick; };
struct Pick { L key; Delta delta; };
struct Stats { L examined=0, skipped=0, candidates=0, fallback=0; };

struct World {
    const Mode mode;
    const U size;
    std::vector<Slot> slots;
    std::vector<Cell> p;
    std::vector<Group> groups;
    std::array<int,64> by_mask;
    std::vector<Entry> ring;
    std::vector<U> seen;
    std::vector<Pick> picks;
    L tail=0;
    U lost_through=0, stamp=0, now=0;

    explicit World(Mode m,U n) : mode(m),size(n),slots(n),p(n) {
        groups.reserve(by_mask.size());
        by_mask.fill(-1);
        if (mode==Journal) {
            ring.resize(std::bit_ceil(std::max(64u,n/8)));
            seen.resize(n);
        }
    }
    U mask(U i) const { return groups[slots[i].group].mask; }
    Id id(U i) const { return {i, slots[i].gen}; }
    bool live(Id e) const {
        return slots[e.slot].group>=0 && slots[e.slot].gen==e.gen;
    }
    const Entry& entry(L seq) const { return ring[seq & (ring.size()-1)]; }
    void note(U i) {
        if (mode==Blocks) {
            auto s=slots[i];
            auto& h=groups[s.group].high[s.row/block];
            h=std::max(h,p[i].tick);
        } else if (mode==Journal) {
            if (tail>=ring.size()) lost_through=entry(tail-ring.size()).tick;
            ring[tail++ & (ring.size()-1)]={id(i),now};
        }
    }
    void link(U i,U m) {
        int& index=by_mask[m];
        if (index<0) {
            index=static_cast<int>(groups.size());
            groups.push_back({m,{},{}});
        }
        auto& g=groups[index];
        U row=static_cast<U>(g.rows.size());
        slots[i].group=index;
        slots[i].row=row;
        g.rows.push_back(id(i));
        if (mode==Blocks && (m&P)) {
            if (row/block==g.high.size()) g.high.push_back(0);
            g.high[row/block]=std::max(g.high[row/block],p[i].tick);
        }
    }
    void unlink(U i) {
        auto s=slots[i];
        auto& g=groups[s.group];
        auto end=g.rows.back();
        g.rows[s.row]=end;
        slots[end.slot].row=s.row;
        if (mode==Blocks && (g.mask&P)) {
            auto& h=g.high[s.row/block];
            h=std::max(h,p[end.slot].tick);
        }
        g.rows.pop_back();
        // Leaving a conservative watermark behind can only cause extra scans.
        slots[i].group=-1;
    }
    void spawn(U i,U m,U value) {
        ++slots[i].gen;
        p[i]={now,value};
        link(i,m);
        if ((m&P) && now) note(i);
    }
    void despawn(U i) { unlink(i); }
    void reshape(U i,U m,U value) {
        U old=mask(i);
        if (m==old) return;
        unlink(i);
        if ((m&P) && !(old&P)) p[i]={now,value};
        link(i,m);
        if ((m&P) && !(old&P)) note(i);
    }
    void write(Id e,U value) {
        if (!live(e) || !(mask(e.slot)&P)) return;
        p[e.slot]={now,value};
        note(e.slot);
    }
    void frame(U t) { require(t>now); now=t; }

    template<bool FilterBlocks>
    void traverse(U since,std::vector<Delta>& out,Stats& s) const {
        for (const auto& g:groups) {
            if (!visible(g.mask)) continue;
            auto scan_rows=[&](size_t lo,size_t hi) {
                s.examined+=hi-lo;
                for (size_t j=lo;j<hi;++j) {
                    auto e=g.rows[j];
                    auto cell=p[e.slot];
                    if (cell.tick>since) out.push_back({e,cell.value});
                }
            };
            if constexpr (FilterBlocks) {
                for (size_t j=0;j<g.rows.size();j+=block) {
                    auto end=std::min(j+block,g.rows.size());
                    if (g.high[j/block]>since) scan_rows(j,end);
                    else s.skipped+=end-j;
                }
            } else scan_rows(0,g.rows.size());
        }
    }

    Stats read(U since,std::vector<Delta>& out) {
        require(since<=now);
        out.clear();
        Stats s;
        if (mode==Scan) traverse<false>(since,out,s);
        if (mode==Blocks) traverse<true>(since,out,s);
        if (mode!=Journal) return s;
        if (since<lost_through) {
            ++s.fallback;
            traverse<false>(since,out,s);
            return s;
        }
        L lo=tail>ring.size()?tail-ring.size():0, hi=tail;
        while (lo<hi) {
            L mid=lo+(hi-lo)/2;
            if (entry(mid).tick<=since) lo=mid+1;
            else hi=mid;
        }
        if (tail-lo>std::max(8u,size/16)) {
            ++s.fallback;
            traverse<false>(since,out,s);
            return s;
        }
        if (++stamp==0) { std::fill(seen.begin(),seen.end(),0); ++stamp; }
        picks.clear();
        for (L j=lo;j<tail;++j) {
            ++s.candidates;
            auto e=entry(j).id;
            if (seen[e.slot]==stamp || !live(e)) continue;
            auto slot=slots[e.slot];
            auto cell=p[e.slot];
            if (!visible(groups[slot.group].mask) || cell.tick<=since) continue;
            seen[e.slot]=stamp;
            picks.push_back({(L(slot.group)<<32)|slot.row,{e,cell.value}});
        }
        std::sort(picks.begin(),picks.end(),[](auto a,auto b){return a.key<b.key;});
        for (auto pick:picks) out.push_back(pick.delta);
        return s;
    }
    size_t index_bytes() const {
        size_t bytes=ring.capacity()*sizeof(Entry)+seen.capacity()*sizeof(U)
                     +picks.capacity()*sizeof(Pick);
        for (const auto& g:groups) bytes+=g.high.capacity()*sizeof(U);
        return bytes;
    }
};

struct Rand {
    U state;
    U get() { state^=state<<13; state^=state>>17; return state^=state<<5; }
};
struct Op { U slot, kind, value; };
void apply(World& w,Op o) {
    if (o.kind==0) w.write(w.id(o.slot),o.value);
    else if (o.kind<=5) w.reshape(o.slot,w.mask(o.slot)^(1u<<(o.kind-1)),o.value);
    else {
        w.despawn(o.slot);
        w.spawn(o.slot,o.value%64,o.value);
    }
}
void init(World& w) {
    Rand r{0x851b7c5e};
    for (U i=0;i<w.size;++i) {
        U x=r.get();
        U m=((x%10<9)?P:0)|((x/16%10<9)?V:0)|((x%8==0)?F:0)
             |((x%16==1)?D:0)|(x/1024%4)*16;
        w.spawn(i,m,i);
    }
}

// Independent slot-first membership oracle; order is imposed only after selection.
std::vector<Delta> oracle(const World& w,U since) {
    std::vector<std::tuple<int,U,U>> pos;
    for (U i=0;i<w.size;++i) {
        auto s=w.slots[i];
        if (s.group<0) continue;
        U m=w.mask(i);
        if ((m&P) && (m&V) && !(m&F) && !(m&D) && w.p[i].tick>since)
            pos.emplace_back(s.group,s.row,i);
    }
    std::sort(pos.begin(),pos.end());
    std::vector<Delta> result;
    for (auto [group,row,i]:pos) result.push_back({w.id(i),w.p[i].value});
    return result;
}

void demo(bool print) {
    std::vector<Delta> out;
    for (auto mode:{Scan,Blocks,Journal}) {
        World w(mode,256);
        for (U i=0;i<5;++i) w.spawn(i,(i==3)?P|V|F:P|V,0);
        w.frame(1);
        w.write(w.id(2),20);
        w.write(w.id(0),5);
        w.write(w.id(0),8);
        w.write(w.id(3),30);
        w.write(w.id(4),40);
        w.frame(2);
        Id stale=w.id(4);
        w.despawn(4);
        w.spawn(4,V,0);
        w.write(stale,888);
        w.reshape(1,P|V|D,0);
        w.reshape(3,P|V,0);
        const std::vector<Delta> expected={{{0,1},8},{{2,1},20},{{3,1},30}};
        w.read(0,out);
        require(out==expected);
        if (print) {
            std::cout<<names[mode]<<" since=0:";
            for (auto x:out)
                std::cout<<" ("<<x.id.slot<<":"<<x.id.gen<<","<<x.position<<")";
            std::cout<<"\n";
        }
        // Intentionally wrong consumers must not pass the exact comparator.
        auto bad=out;
        std::swap(bad[0],bad[1]); require(bad!=expected);
        bad=out; bad[1]=bad[0]; require(bad!=expected);
        bad=out; bad.push_back({stale,40}); require(bad!=expected);
        w.read(1,out); require(out.empty());

        // A recent replacement occupies the old slot with a different generation.
        w.reshape(4,P|V,88);
        w.read(1,out);
        require(out==std::vector<Delta>{{{4,2},88}});
        w.despawn(4);
        w.spawn(4,P|V,89);
        w.write(stale,999);
        w.read(1,out);
        require(out==std::vector<Delta>{{{4,3},89}});

        w.frame(3);
        for (U i=0;i<100;++i) w.write(w.id(0),i);
        auto s=w.read(0,out); require(out==oracle(w,0));
        if (mode==Journal) require(s.fallback==1 && w.lost_through==3);
        w.read(3,out); require(out.empty());
    }
    if (!print) std::cout<<"PASS fixed trace, order/duplicate/stale negative controls, tick boundary and overflow\n";
}

void test() {
    demo(false);
    // Move a changed last row into an otherwise clean block and back out.
    World w(Blocks,256);
    for (U i=0;i<130;++i) w.spawn(i,P|V,0);
    w.frame(1);
    w.write(w.id(129),3);
    w.reshape(0,P|V|F,0);
    std::vector<Delta> a,b;
    w.read(0,a);
    require(a==std::vector<Delta>{{{129,1},3}});
    w.reshape(129,P|V|F,0);
    w.read(0,a); require(a.empty());
    w.reshape(129,P|V,0);
    w.read(0,a); require(a==std::vector<Delta>{{{129,1},3}});

    World x(Scan,1024), y(Blocks,1024), z(Journal,1024);
    for (auto* m:{&x,&y,&z}) init(*m);
    U reads=0;
    for (U seed=1;seed<=8;++seed) {
        Rand r{seed*0x9e3779b9u};
        for (U f=1;f<=192;++f) {
            U t=(seed-1)*192+f;
            for (auto* m:{&x,&y,&z}) m->frame(t);
            for (U k=0, count=1+r.get()%80;k<count;++k) {
                auto slot=r.get()%x.size, kind=r.get()%13, value=r.get();
                Op op{slot,kind<7?kind:0,value};
                for (auto* m:{&x,&y,&z}) apply(*m,op);
            }
            for (U since:{0u,t-1,t>9?t-9:0u,t}) {
                x.read(since,a); require(a==oracle(x,since));
                y.read(since,b); require(a==b);
                z.read(since,b); require(a==b);
                ++reads;
            }
        }
    }
    std::cout<<"PASS block swap/relocation and "<<reads<<" exact differential reads\n";
}

struct Case { const char* name; U n,writes,churn,window; bool clump; };
const Case cases[]={
    {"sparse",1u<<20,256,0,1,false},
    {"clustered",1u<<20,2048,0,1,true},
    {"lag-8",1u<<20,512,0,8,false},
    {"structural",1u<<20,256,8192,1,false},
    {"all-dirty",1u<<18,1u<<18,0,1,true},
};
using Clock=std::chrono::steady_clock;
double us(Clock::duration d) { return std::chrono::duration<double,std::micro>(d).count(); }
double pct(std::vector<double> v,size_t n) {
    std::sort(v.begin(),v.end()); return v[(n*v.size()+99)/100-1];
}
struct Trial {
    std::vector<double> read,frame;
    L check=0,hits=0,examined=0,skipped=0,candidates=0,fallback=0;
    size_t index=0;
};
Trial run(const Case& c,Mode mode) {
    constexpr U warm=16, timed=120;
    World w(mode,c.n);
    init(w);
    Rand r{0x13579bdf};
    std::vector<Delta> out;
    std::vector<Op> ops;
    ops.reserve(c.writes+c.churn);
    Trial a;
    for (U t=1;t<=warm+timed;++t) {
        ops.clear();
        U start=r.get()&(c.n-1);
        for (U i=0;i<c.writes;++i) {
            auto j=c.clump?(start+i)&(c.n-1):r.get()&(c.n-1);
            ops.push_back({j,0,r.get()});
        }
        for (U i=0;i<c.churn;++i) {
            auto j=r.get()&(c.n-1), kind=1+r.get()%6, value=r.get();
            ops.push_back({j,kind,value});
        }
        auto begin=Clock::now();
        w.frame(t);
        for (auto o:ops) apply(w,o);
        auto mid=Clock::now();
        auto s=w.read(t>c.window?t-c.window:0,out);
        auto end=Clock::now();
        if (t<=warm) continue;
        a.read.push_back(us(end-mid));
        a.frame.push_back(us(end-begin));
        a.examined+=s.examined; a.skipped+=s.skipped;
        a.candidates+=s.candidates; a.fallback+=s.fallback;
        a.hits+=out.size();
        // Non-cryptographic, order-sensitive observation outside the timer.
        a.check=a.check*1099511628211ull+out.size()+t;
        for (auto x:out) {
            a.check=a.check*1099511628211ull+x.id.slot;
            a.check=a.check*1099511628211ull+x.id.gen;
            a.check=a.check*1099511628211ull+x.position;
        }
    }
    a.index=w.index_bytes();
    return a;
}
void benchmark() {
    std::cout<<"case mode read_p50_us read_p95_us frame_p50_us frame_p95_us "
                "rows_per_read skipped_per_read events_per_read fallbacks/240 "
                "index_bytes updates/120 checksum\n";
    for (const auto& c:cases) {
        std::array<Trial,3> trials;
        for (int rep=0;rep<2;++rep) {
            for (int j=0;j<3;++j) {
                auto m=Mode(rep?2-j:j);
                auto a=run(c,m);
                auto& b=trials[m];
                if (rep) require(a.check==b.check && a.hits==b.hits);
                b.read.insert(b.read.end(),a.read.begin(),a.read.end());
                b.frame.insert(b.frame.end(),a.frame.begin(),a.frame.end());
                b.examined+=a.examined; b.skipped+=a.skipped;
                b.candidates+=a.candidates; b.fallback+=a.fallback;
                b.check=a.check; b.hits=a.hits; b.index=std::max(b.index,a.index);
            }
        }
        for (auto m:{Scan,Blocks,Journal}) {
            const auto& b=trials[m];
            require(b.check==trials[Scan].check && b.hits==trials[Scan].hits);
            std::cout<<c.name<<' '<<names[m]<<' '<<std::fixed<<std::setprecision(2)
                     <<pct(b.read,50)<<' '<<pct(b.read,95)<<' '
                     <<pct(b.frame,50)<<' '<<pct(b.frame,95)<<' '
                     <<b.examined/240<<' '<<b.skipped/240<<' '<<b.candidates/240<<' '
                     <<b.fallback<<' '<<b.index<<' '<<b.hits<<' '<<std::hex<<b.check
                     <<std::dec<<"\n";
        }
    }
}
int main(int argc,char** argv) {
    std::string_view arg=argc==2?argv[1]:"";
    if (arg=="--test") test();
    else if (arg=="--bench") benchmark();
    else if (arg=="--demo") demo(true);
    else { std::cerr<<"usage: bench --test|--demo|--bench\n"; return 2; }
}
