const std = @import("std");
const testing = std.testing;
const World = @import("ecs.zig").World;
const time = @import("time.zig");

test "startup runs once, first runs every frame, duplicate plugins fail" {
    const Count = struct { value: usize = 0 };
    const Plugin = struct {
        pub fn build(_: @This(), a: *App) !void {
            try a.world.insertResource(Count{});
            try a.addSystem(.startup, startup);
            try a.addSystem(.first, frame);
        }
        fn startup(w: *World) !void {
            w.resourceMut(Count).?.value += 10;
        }
        fn frame(w: *World) !void {
            w.resourceMut(Count).?.value += 1;
        }
    };
    var a = try App.init(testing.allocator);
    defer a.deinit();
    try a.addPlugin(Plugin{});
    try testing.expectError(error.DuplicatePlugin, a.addPlugin(Plugin{}));
    try a.update();
    try testing.expectEqual(11, a.world.resource(Count).?.value);
    try a.update();
    try testing.expectEqual(12, a.world.resource(Count).?.value);
}

test "fixed system failure restores the virtual clock before propagating" {
    var a = try App.init(testing.allocator);
    defer a.deinit();
    try a.addPlugin(TimePlugin{ .strategy = .{ .fixed_timesteps = 2 } });
    try a.addSystem(.fixed_update, struct {
        fn fail(_: *World) !void {
            return error.FixedFailure;
        }
    }.fail);
    try a.update();
    try testing.expectError(error.FixedFailure, a.update());
    try testing.expectEqual(31250000, a.world.resource(time.Time(void)).?.delta_ns);
    try testing.expectEqual(15625000, a.world.resource(time.Time(time.Fixed)).?.context.overstep_ns);
}

test "app setup survives every allocation failure without leaks" {
    try testing.checkAllAllocationFailures(testing.allocator, struct {
        fn run(gpa: std.mem.Allocator) !void {
            var a = try App.init(gpa);
            defer a.deinit();
            try a.addPlugin(TimePlugin.init(std.testing.io));
            try a.update();
        }
    }.run, .{});
}

const Allocator = std.mem.Allocator;
const storage = @import("ecs/storage.zig");

pub const Stage = enum {
    pre_startup,
    startup,
    post_startup,
    first,
    pre_update,
    before_fixed,
    fixed_first,
    fixed_pre_update,
    fixed_update,
    fixed_post_update,
    fixed_last,
    after_fixed,
    update,
    spawn_scene,
    post_update,
    last,
};

pub const System = *const fn (*World) anyerror!void;

pub const App = struct {
    world: World,
    systems: [std.meta.fieldNames(Stage).len]std.ArrayList(System) = @splat(.empty),
    plugins: std.ArrayList(storage.Key) = .empty,
    started: bool = false,
    building: usize = 0,
    failed: bool = false,

    pub fn init(gpa: Allocator) !App {
        return .{ .world = try World.init(gpa) };
    }

    pub fn deinit(self: *App) void {
        for (&self.systems) |*list| list.deinit(self.world.gpa);
        self.plugins.deinit(self.world.gpa);
        self.world.deinit();
        self.* = undefined;
    }

    pub fn hasPlugin(self: *const App, comptime T: type) bool {
        for (self.plugins.items) |token| if (token == storage.key(T)) return true;
        return false;
    }

    /// A failed build may have mutated the world. Reject further updates
    /// instead of executing partially installed systems.
    pub fn addPlugin(self: *App, plugin: anytype) !void {
        if (self.failed) return error.PluginBuildFailed;
        const T = @TypeOf(plugin);
        const unique = if (@hasDecl(T, "unique")) T.unique else true;
        if (unique and self.hasPlugin(T)) return error.DuplicatePlugin;
        try self.plugins.append(self.world.gpa, storage.key(T));
        self.building += 1;
        defer self.building -= 1;
        errdefer self.failed = true;
        try plugin.build(self);
    }

    pub fn addSystem(self: *App, stage: Stage, system: System) !void {
        try self.systems[@backingInt(stage)].append(self.world.gpa, system);
    }

    fn run(self: *App, stage: Stage) !void {
        for (self.systems[@backingInt(stage)].items) |system| {
            _ = self.world.advanceTick();
            try system(&self.world);
        }
    }

    pub fn update(self: *App) !void {
        if (self.failed) return error.PluginBuildFailed;
        if (self.building != 0) return error.PluginBuilding;
        if (!self.started) {
            try self.run(.pre_startup);
            try self.run(.startup);
            try self.run(.post_startup);
            self.started = true;
        }
        try self.run(.first);
        try self.run(.pre_update);
        try self.run(.before_fixed);
        if (self.hasPlugin(TimePlugin)) try self.runFixed();
        try self.run(.after_fixed);
        try self.run(.update);
        try self.run(.spawn_scene);
        try self.run(.post_update);
        try self.run(.last);
    }

    fn runFixed(self: *App) !void {
        const w = &self.world;
        const delta = (w.resource(VirtualClock) orelse return error.MissingClock).delta_ns;
        try (w.resourceMut(FixedClock) orelse return error.MissingClock).context.accumulate(delta);
        defer {
            if (w.resourceMut(Clock)) |clock| {
                if (w.resource(VirtualClock)) |v| clock.* = v.asGeneric();
            }
        }
        while (true) {
            // Reborrow on every iteration. A system can change the timestep
            // or reallocate component storage during the preceding step.
            const fixed = w.resourceMut(FixedClock) orelse return error.MissingClock;
            if (!try time.Fixed.expend(fixed)) break;
            const clock = w.resourceMut(Clock) orelse return error.MissingClock;
            clock.* = fixed.asGeneric();
            try self.run(.fixed_first);
            try self.run(.fixed_pre_update);
            try self.run(.fixed_update);
            try self.run(.fixed_post_update);
            try self.run(.fixed_last);
        }
    }
};

const Clock = time.Time(void);
const RealClock = time.Time(time.Real);
const VirtualClock = time.Time(time.Virtual);
const FixedClock = time.Time(time.Fixed);

pub const TimeUpdateStrategy = union(enum) {
    automatic: std.Io,
    instant: u128,
    duration: u128,
    fixed_timesteps: u32,
};

pub const TimePlugin = struct {
    strategy: TimeUpdateStrategy,

    pub fn init(io: std.Io) TimePlugin {
        return .{ .strategy = .{ .automatic = io } };
    }

    fn now(io: std.Io) u128 {
        return @intCast(std.Io.Clock.awake.now(io).toNanoseconds());
    }

    pub fn build(self: TimePlugin, a: *App) !void {
        try a.world.initResource(Clock{});
        const startup_ns = switch (self.strategy) {
            .automatic => |io| now(io),
            else => 0,
        };
        try a.world.initResource(RealClock{ .context = .{ .startup_ns = startup_ns } });
        try a.world.initResource(VirtualClock{});
        try a.world.initResource(FixedClock{});
        try a.world.initResource(self.strategy);
        try a.addSystem(.first, updateTime);
    }

    fn updateTime(w: *World) !void {
        const real = w.resourceMut(RealClock) orelse return error.MissingClock;
        const virtual = w.resourceMut(VirtualClock) orelse return error.MissingClock;
        const clock = w.resourceMut(Clock) orelse return error.MissingClock;
        const strategy = w.resource(TimeUpdateStrategy) orelse return error.MissingTimeStrategy;
        switch (strategy.*) {
            .automatic => |io| try time.Real.updateAt(real, now(io)),
            .instant => |ns| try time.Real.updateAt(real, ns),
            .duration => |ns| try time.Real.updateBy(real, ns),
            .fixed_timesteps => |n| {
                const fixed = w.resource(FixedClock) orelse return error.MissingClock;
                try time.Real.updateBy(real, fixed.context.timestep_ns * n);
            },
        }
        try time.Virtual.update(virtual, real.delta_ns);
        clock.* = virtual.asGeneric();
    }
};

test "default time plugin samples monotonic time on the first frame" {
    var a = try App.init(testing.allocator);
    defer a.deinit();
    try a.addPlugin(TimePlugin.init(std.testing.io));
    try a.update();
    const real = a.world.resource(RealClock).?;
    try testing.expect(real.context.first_update_ns.? > 0);
    try testing.expectEqual(0, real.delta_ns);
}

test "a failed plugin cannot leave runnable partial systems" {
    const Plugin = struct {
        pub fn build(_: @This(), a: *App) !void {
            try testing.expectError(error.PluginBuilding, a.update());
            return error.BadConfiguration;
        }
    };
    var a = try App.init(testing.allocator);
    defer a.deinit();
    try testing.expectError(error.BadConfiguration, a.addPlugin(Plugin{}));
    try testing.expectError(error.PluginBuildFailed, a.update());
    try testing.expectError(error.PluginBuildFailed, a.addPlugin(TimePlugin.init(std.testing.io)));
}
