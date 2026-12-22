const std = @import("std");
const testing = std.testing;

test "stopwatch saturates and reset preserves pause" {
    var watch: Stopwatch = .{};
    watch.tick(max_ns - 1);
    watch.tick(2);
    try testing.expectEqual(max_ns, watch.elapsed_ns);
    watch.paused = true;
    watch.reset();
    watch.tick(10);
    try testing.expectEqual(0, watch.elapsed_ns);
    watch.paused = false;
    watch.tick(12);
    try testing.expectEqual(12, watch.elapsed_ns);
}

test "one-shot clamps and keeps finished but clears the edge" {
    var timer = Timer.init(10, .once);
    timer.almostFinish();
    try testing.expectEqual(1, timer.remaining());
    try testing.expect(!timer.finished);
    timer.tick(3);
    try testing.expect(timer.finished and timer.justFinished());
    try testing.expectEqual(10, timer.watch.elapsed_ns);
    timer.watch.paused = true;
    timer.tick(0);
    try testing.expect(timer.finished and !timer.justFinished());
    timer.reset();
    try testing.expect(timer.watch.paused and !timer.finished);
}

test "repeating timers count crossings, retain remainder and clear on pause" {
    var timer = Timer.init(10, .repeating);
    timer.tick(34);
    try testing.expectEqual(3, timer.times_finished_this_tick);
    try testing.expectEqual(6, timer.remaining());
    try testing.expectEqual(@as(f32, 0.4), timer.fraction());
    timer.watch.paused = true;
    timer.finish();
    try testing.expect(!timer.finished and !timer.justFinished());
    timer.watch.paused = false;
    timer.finish();
    try testing.expect(timer.justFinished());
    try testing.expectEqual(0, timer.watch.elapsed_ns);
}

test "zero periods and enormous ticks saturate counts" {
    var timer = Timer.init(0, .repeating);
    try testing.expectEqual(1, timer.fraction());
    timer.tick(0);
    try testing.expectEqual(std.math.maxInt(u32), timer.times_finished_this_tick);
    timer.duration_ns = 3;
    timer.tick(1 << 50);
    try testing.expectEqual(std.math.maxInt(u32), timer.times_finished_this_tick);
    try testing.expectEqual(1, timer.watch.elapsed_ns);
}

/// Largest nanosecond count representable by a Bevy Duration.
pub const max_ns: u128 = (@as(u128, 1) << 64) * std.time.ns_per_s - 1;

pub fn seconds(comptime Float: type, ns: u128) Float {
    const whole: Float = @floatFromInt(ns / std.time.ns_per_s);
    const nanos: Float = @floatFromInt(ns % std.time.ns_per_s);
    return whole + nanos / std.time.ns_per_s;
}

pub const Stopwatch = struct {
    elapsed_ns: u128 = 0,
    paused: bool = false,

    pub fn tick(self: *Stopwatch, delta_ns: u128) void {
        if (!self.paused) self.elapsed_ns = @min(max_ns, self.elapsed_ns +| delta_ns);
    }

    pub fn reset(self: *Stopwatch) void {
        self.elapsed_ns = 0;
    }
};

pub const Timer = struct {
    pub const Mode = enum { once, repeating };

    watch: Stopwatch = .{},
    duration_ns: u128 = 0,
    mode: Mode = .once,
    finished: bool = false,
    times_finished_this_tick: u32 = 0,

    pub fn fromSeconds(value: f32, mode: Mode) !Timer {
        return init(try nanosFromSeconds(value), mode);
    }

    pub fn init(duration_ns: u128, mode: Mode) Timer {
        return .{ .duration_ns = duration_ns, .mode = mode };
    }

    pub fn setMode(self: *Timer, mode: Mode) void {
        if (self.mode == .once and mode == .repeating and self.finished) {
            self.watch.reset();
            self.finished = self.justFinished();
        }
        self.mode = mode;
    }

    pub fn justFinished(self: Timer) bool {
        return self.times_finished_this_tick != 0;
    }

    pub fn tick(self: *Timer, delta_ns: u128) void {
        self.times_finished_this_tick = 0;
        if (self.watch.paused) {
            if (self.mode == .repeating) self.finished = false;
            return;
        }
        if (self.mode == .once and self.finished) return;
        self.watch.tick(delta_ns);
        const elapsed = self.watch.elapsed_ns;
        self.finished = elapsed >= self.duration_ns;
        if (!self.finished) return;

        switch (self.mode) {
            .once => {
                self.times_finished_this_tick = 1;
                self.watch.elapsed_ns = self.duration_ns;
            },
            .repeating => {
                const limit = std.math.maxInt(u32);
                self.times_finished_this_tick = if (self.duration_ns == 0) limit else @intCast(@min(limit, elapsed / self.duration_ns));
                // Upstream reconstructs the remainder through Duration::from_nanos(u64).
                self.watch.elapsed_ns = if (self.duration_ns == 0) 0 else @as(u64, @truncate(elapsed % self.duration_ns));
            },
        }
    }

    pub fn reset(self: *Timer) void {
        self.watch.reset();
        self.finished = false;
        self.times_finished_this_tick = 0;
    }

    pub fn remaining(self: Timer) u128 {
        return self.duration_ns -| self.watch.elapsed_ns;
    }

    pub fn fraction(self: Timer) f32 {
        return if (self.duration_ns == 0) 1 else seconds(f32, self.watch.elapsed_ns) / seconds(f32, self.duration_ns);
    }

    pub fn fractionRemaining(self: Timer) f32 {
        return 1 - self.fraction();
    }

    pub fn finish(self: *Timer) void {
        self.tick(self.remaining());
    }

    pub fn almostFinish(self: *Timer) void {
        self.tick(self.remaining() -| 1);
    }
};

pub const clocks = @import("time/clocks.zig");
pub const Time = clocks.Time;
pub const Moment = clocks.Moment;
pub const Fixed = clocks.Fixed;
pub const Virtual = clocks.Virtual;
pub const Real = clocks.Real;
test {
    _ = clocks;
}

test "seconds round to nearest nanosecond with ties to even" {
    try testing.expectEqual(976562, try fromSeconds(1.0 / 1024.0));
    try testing.expectEqual(2929688, try fromSeconds(3.0 / 1024.0));
    try testing.expectEqual(0, try fromSeconds(0));
    try testing.expectError(error.InvalidDuration, fromSeconds(-1));
    try testing.expectError(error.InvalidDuration, fromSeconds(std.math.nan(f64)));
    try testing.expectError(error.InvalidDuration, fromSeconds(0x1p64));
    const timer = try Timer.fromSeconds(0.1, .once);
    try testing.expectEqual(100000001, timer.duration_ns);
}

pub const fromSeconds = nanosFromSeconds;

/// Scale the exact binary significand before rounding. An f64 multiplied by
/// 10^9 needs up to 83 bits, so f128 preserves all significant digits.
fn nanosFromSeconds(value: f64) !u128 {
    if (!(value >= 0 and value < 0x1p64)) return error.InvalidDuration;
    const ns = @as(f128, value) * std.time.ns_per_s;
    const floor: u128 = @intFromFloat(ns);
    const fraction = ns - @as(f128, @floatFromInt(floor));
    return floor + @as(u128, @intFromBool(fraction > 0.5 or (fraction == 0.5 and floor & 1 == 1)));
}
