const std = @import("std");
const testing = std.testing;

test "change detection handles wrap, inclusive current tick and exclusive last run" {
    const last: Tick = .{ .value = 0xfffffffe };
    const now: Tick = .{ .value = 1 };
    try testing.expect(now.isNewerThan(last, now));
    try testing.expect((Tick{ .value = 0 }).isNewerThan(last, now));
    try testing.expect(!last.isNewerThan(last, now));
    var old: Tick = .{ .value = now.value -% (Tick.max_age + 1) };
    try testing.expect(old.clampAge(now));
    try testing.expectEqual(Tick.max_age, now.value -% old.value);
    try testing.expect(!old.clampAge(now));
    try testing.expect(!old.isNewerThan(.{ .value = now.value -% (Tick.max_age + 2) }, now));
}

pub const Tick = struct {
    value: u32,
    pub const check_threshold = 518_400_000;
    pub const max_age = std.math.maxInt(u32) - (2 * check_threshold - 1);

    pub fn isNewerThan(self: Tick, last: Tick, now: Tick) bool {
        return now.value -% self.value < @min(max_age, now.value -% last.value);
    }

    pub fn clampAge(self: *Tick, now: Tick) bool {
        if (now.value -% self.value <= max_age) return false;
        self.value = now.value -% max_age;
        return true;
    }
};
