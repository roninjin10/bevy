const std = @import("std");
const bevy = @import("bevy");
const World = bevy.ecs.World;
const app = bevy.app;
const time = bevy.time;
const Clock = time.Time(void);
const trace: []const u8 = @embedFile("trace");
const Cursor = struct { offset: usize = 0 };

fn record(comptime id: u8) app.System {
    return struct {
        fn run(w: *World) !void {
            const cursor = w.resourceMut(Cursor).?;
            const clock = w.resource(Clock).?;
            const offset = cursor.offset;
            errdefer std.debug.print("schedule mismatch at record {d}\n", .{offset / 17});
            try std.testing.expect(offset + 17 <= trace.len);
            const row = trace[offset..][0..17];
            try std.testing.expectEqual(row[0], id);
            try std.testing.expectEqual(std.mem.readInt(u64, row[1..9], .little), clock.elapsed_ns);
            try std.testing.expectEqual(std.mem.readInt(u64, row[9..17], .little), clock.delta_ns);
            cursor.offset += 17;
        }
    }.run;
}

test "Bevy app schedule and current clock match across 128 frames" {
    var a = try app.App.init(std.testing.allocator);
    defer a.deinit();
    try a.addPlugin(app.TimePlugin.init(std.testing.io));
    try a.world.insertResource(Cursor{});
    const stages = [_]app.Stage{ .pre_startup, .startup, .post_startup, .pre_update, .fixed_first, .fixed_pre_update, .fixed_update, .fixed_post_update, .fixed_last, .update, .spawn_scene, .post_update, .last };
    inline for (stages, 0..) |stage, i| try a.addSystem(stage, record(i));
    for (0..128) |i| {
        const v = &a.world.resourceMut(time.Time(time.Virtual)).?.context;
        switch (i) {
            8 => v.paused = true,
            12 => v.paused = false,
            28 => try v.setRelativeSpeed(2),
            64 => try a.world.resourceMut(time.Time(time.Fixed)).?.context.setHz(50),
            72 => try v.setRelativeSpeed(0.25),
            else => {},
        }
        a.world.resourceMut(app.TimeUpdateStrategy).?.* = .{ .duration = (i * 37 + 12) % 149 * std.time.ns_per_ms };
        try a.update();
    }
    try std.testing.expect(trace.len > 0);
    try std.testing.expectEqual(trace.len, a.world.resource(Cursor).?.offset);
}
