const std = @import("std");
const testing = std.testing;
const time = @import("../time.zig");
const ms = std.time.ns_per_ms;
const sec = std.time.ns_per_s;

test "clock wraps on advance, accepts stationary time and rejects reversal" {
    var clock: Time(void) = .{};
    try clock.advanceBy(3600 * sec + 4);
    try testing.expectEqual(4, clock.wrapped_ns);
    try clock.setWrapPeriod(7000 * sec);
    try testing.expectEqual(4, clock.wrapped_ns);
    try clock.advanceTo(clock.elapsed_ns);
    try testing.expectEqual(0, clock.delta_ns);
    try testing.expectEqual(3600 * sec + 4, clock.wrapped_ns);
    try testing.expectError(error.InvalidPeriod, clock.setWrapPeriod(0));
    try testing.expectError(error.Backwards, clock.advanceTo(12));
    try testing.expectError(error.Overflow, clock.advanceBy(time.max_ns));
    try testing.expectEqual(3600 * sec + 4, clock.elapsed_ns);
}

test "moments require an explicit clock cast and support checked differences" {
    var clock: Time(Virtual) = .{};
    try clock.advanceBy(10);
    const first = clock.capture();
    try clock.advanceBy(15);
    const second = clock.capture();
    try testing.expectEqual(15, first.elapsed(&clock));
    try testing.expectEqual(0, first.durationSince(second));
    try testing.expect(first.checkedDurationSince(second) == null);
    try testing.expect(second.checkedAdd(time.max_ns) == null);
    try testing.expect(first.checkedSub(11) == null);
    try testing.expectEqual(second, first.checkedAdd(15).?);
    try testing.expectEqual(first, second.checkedSub(15).?);
    try testing.expectEqual(clock.asGeneric().capture(), second.cast(void));
    try testing.expect(Moment(Virtual) != Moment(Fixed));
}

test "real clock excludes startup delay and saturates a backwards sample" {
    var real: Time(Real) = .{ .context = .{ .startup_ns = 100 } };
    try Real.updateBy(&real, 10);
    try testing.expectEqual(110, real.context.first_update_ns.?);
    try testing.expectEqual(0, real.elapsed_ns);
    try Real.updateAt(&real, 105);
    try testing.expectEqual(0, real.delta_ns);
    try Real.updateBy(&real, 20);
    try testing.expectEqual(20, real.elapsed_ns);
    try testing.expectEqual(125, real.context.last_update_ns.?);
}

test "virtual speed applies before clamp and effective speed lags pause" {
    var v: Time(Virtual) = .{};
    try v.context.setRelativeSpeed(2);
    try Virtual.update(&v, 200 * ms);
    try testing.expectEqual(250 * ms, v.delta_ns);
    try testing.expectEqual(1.25, v.context.effective_speed);
    v.context.paused = true;
    try testing.expect(!v.context.wasPaused());
    try Virtual.update(&v, sec);
    try testing.expect(v.context.wasPaused());
    try testing.expectEqual(0, v.delta_ns);
    v.context.paused = false;
    try v.context.setRelativeSpeed(0.5);
    try Virtual.update(&v, 100 * ms);
    try testing.expectEqual(300 * ms, v.elapsed_ns);
    try testing.expectError(error.InvalidSpeed, v.context.setRelativeSpeed(-1));
    try testing.expectError(error.InvalidSpeed, v.context.setRelativeSpeed(std.math.inf(f64)));
    try testing.expectError(error.InvalidPeriod, v.context.setMaxDelta(0));
}

test "fixed clock retains remainder across changes and discards saturating" {
    var f: Time(Fixed) = .{};
    try testing.expectEqual(15625000, f.context.timestep_ns);
    try f.context.setHz(4);
    try f.context.accumulate(625 * ms);
    try testing.expect(try Fixed.expend(&f));
    try testing.expect(try Fixed.expend(&f));
    try testing.expect(!try Fixed.expend(&f));
    try testing.expectEqual(0.5, f.context.overstepFraction(f32));
    try f.context.setTimestep(100 * ms);
    try testing.expect(try Fixed.expend(&f));
    try testing.expectEqual(600 * ms, f.elapsed_ns);
    try testing.expectEqual(0.25, f.context.overstepFraction(f64));
    f.context.discard(sec);
    try testing.expectEqual(0, f.context.overstep_ns);
    try testing.expectError(error.InvalidPeriod, f.context.setHz(0));
    try testing.expectError(error.InvalidPeriod, f.context.setHz(1e20));
    try testing.expectError(error.InvalidPeriod, f.context.setTimestep(0));
}

/// Context selects a distinct clock and moment type at compile time.
pub fn Time(comptime Context: type) type {
    return struct {
        const Self = @This();
        context: Context = if (Context == void) {} else .{},
        delta_ns: u128 = 0,
        elapsed_ns: u128 = 0,
        wrapped_ns: u128 = 0,
        wrap_period_ns: u128 = 3600 * sec,

        pub fn advanceBy(self: *Self, ns: u128) !void {
            const next = try add(self.elapsed_ns, ns);
            self.delta_ns = ns;
            self.elapsed_ns = next;
            // Bevy's duration_rem narrows the quotient to u32.
            const wraps: u32 = @truncate(next / self.wrap_period_ns);
            self.wrapped_ns = next - self.wrap_period_ns * wraps;
        }

        pub fn advanceTo(self: *Self, ns: u128) !void {
            if (ns < self.elapsed_ns) return error.Backwards;
            try self.advanceBy(ns - self.elapsed_ns);
        }

        pub fn setWrapPeriod(self: *Self, ns: u128) !void {
            self.wrap_period_ns = try period(ns);
        }

        pub fn capture(self: *const Self) Moment(Context) {
            return .{ .ns = self.elapsed_ns };
        }

        pub fn asGeneric(self: *const Self) Time(void) {
            return .{
                .delta_ns = self.delta_ns,
                .elapsed_ns = self.elapsed_ns,
                .wrapped_ns = self.wrapped_ns,
                .wrap_period_ns = self.wrap_period_ns,
            };
        }
    };
}

pub fn Moment(comptime Context: type) type {
    return struct {
        const Self = @This();
        ns: u128,

        pub fn cast(self: Self, comptime Other: type) Moment(Other) {
            return .{ .ns = self.ns };
        }

        pub fn elapsed(self: Self, clock: *const Time(Context)) u128 {
            return clock.capture().durationSince(self);
        }

        pub fn checkedAdd(self: Self, offset: u128) ?Self {
            return .{ .ns = add(self.ns, offset) catch return null };
        }

        pub fn checkedSub(self: Self, offset: u128) ?Self {
            if (offset > self.ns) return null;
            return .{ .ns = self.ns - offset };
        }

        pub fn durationSince(self: Self, earlier: Self) u128 {
            return self.ns -| earlier.ns;
        }

        pub fn checkedDurationSince(self: Self, earlier: Self) ?u128 {
            if (self.ns < earlier.ns) return null;
            return self.ns - earlier.ns;
        }
    };
}

fn period(ns: u128) !u128 {
    if (ns == 0 or ns > time.max_ns) return error.InvalidPeriod;
    return ns;
}

fn add(a: u128, b: u128) !u128 {
    if (b > time.max_ns - a) return error.Overflow;
    return a + b;
}

pub const Real = struct {
    startup_ns: u128 = 0,
    first_update_ns: ?u128 = null,
    last_update_ns: ?u128 = null,

    /// Supply samples from a single monotonic time origin.
    pub fn updateAt(clock: *Time(Real), instant_ns: u128) !void {
        const ctx = &clock.context;
        if (ctx.last_update_ns) |last| {
            try clock.advanceBy(instant_ns -| last);
        } else {
            ctx.first_update_ns = instant_ns;
        }
        ctx.last_update_ns = instant_ns;
    }

    pub fn updateBy(clock: *Time(Real), ns: u128) !void {
        try updateAt(clock, try add(clock.context.last_update_ns orelse clock.context.startup_ns, ns));
    }
};

pub const Virtual = struct {
    max_delta_ns: u128 = 250 * ms,
    relative_speed: f64 = 1,
    effective_speed: f64 = 1,
    paused: bool = false,

    pub fn setMaxDelta(self: *Virtual, ns: u128) !void {
        self.max_delta_ns = try period(ns);
    }

    pub fn setRelativeSpeed(self: *Virtual, speed: f64) !void {
        if (speed < 0 or !std.math.isFinite(speed)) return error.InvalidSpeed;
        self.relative_speed = speed;
    }

    pub fn wasPaused(self: Virtual) bool {
        return self.effective_speed == 0;
    }

    pub fn update(clock: *Time(Virtual), raw_ns: u128) !void {
        const ctx = &clock.context;
        const speed = if (ctx.paused) 0 else ctx.relative_speed;
        const scaled = if (speed == 1) raw_ns else try time.fromSeconds(time.seconds(f64, raw_ns) * speed);
        try clock.advanceBy(@min(scaled, ctx.max_delta_ns));
        ctx.effective_speed = if (scaled > ctx.max_delta_ns)
            time.seconds(f64, ctx.max_delta_ns) / time.seconds(f64, raw_ns)
        else
            speed;
    }
};

pub const Fixed = struct {
    timestep_ns: u128 = sec / 64,
    overstep_ns: u128 = 0,

    pub fn setTimestep(self: *Fixed, ns: u128) !void {
        self.timestep_ns = try period(ns);
    }

    pub fn setHz(self: *Fixed, hz: f64) !void {
        if (hz <= 0 or !std.math.isFinite(hz)) return error.InvalidPeriod;
        try self.setTimestep(time.fromSeconds(1 / hz) catch return error.InvalidPeriod);
    }

    pub fn accumulate(self: *Fixed, ns: u128) !void {
        self.overstep_ns = try add(self.overstep_ns, ns);
    }

    pub fn discard(self: *Fixed, ns: u128) void {
        self.overstep_ns -|= ns;
    }

    pub fn overstepFraction(self: Fixed, comptime Float: type) Float {
        return time.seconds(Float, self.overstep_ns) / time.seconds(Float, self.timestep_ns);
    }

    pub fn expend(clock: *Time(Fixed)) !bool {
        const ctx = &clock.context;
        if (ctx.overstep_ns < ctx.timestep_ns) return false;
        try clock.advanceBy(ctx.timestep_ns);
        ctx.overstep_ns -= ctx.timestep_ns;
        return true;
    }
};

test "duration_rem retains Bevy's truncated u32 quotient after 2^32 periods" {
    var clock: Time(void) = .{};
    try clock.setWrapPeriod(1);
    try clock.advanceBy((1 << 32) + 2);
    try testing.expectEqual(1 << 32, clock.wrapped_ns);
}
