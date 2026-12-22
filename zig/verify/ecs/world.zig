const std = @import("std");
const ecs = @import("bevy").ecs;
const testing = std.testing;
const Position = struct { x: i32 };
const Velocity = struct { x: i32 };

test "Bevy world trace with replacement, component removal, queries and ID reuse" {
    var world = try ecs.World.init(testing.allocator);
    defer world.deinit();
    var slots: [64]ecs.Entity = @splat(.placeholder);
    const trace: []const u8 = @embedFile("trace");
    const stride = 23;
    try testing.expectEqual(4096 * stride, trace.len);
    for (0..trace.len / stride) |i| {
        const row = trace[i * stride ..][0..stride];
        const id = &slots[row[1]];
        const value = std.mem.readInt(i32, row[2..6], .little);
        errdefer std.debug.print("operation {d} (kind {d}, slot {d}, entity {f})\n", .{ i, row[0], row[1], id.* });
        switch (row[0]) {
            0 => id.* = try world.spawn(.{Position{ .x = value }}),
            1 => try world.insert(id.*, Position{ .x = value }),
            2 => try world.insert(id.*, Velocity{ .x = value }),
            3 => _ = world.remove(id.*, Position),
            4 => _ = world.remove(id.*, Velocity),
            5 => try testing.expect(world.despawn(id.*)),
            6 => {
                var q = world.query(&.{ *Position, *const Velocity });
                while (q.next()) |pair| pair[0].x += pair[1].x;
            },
            7 => {},
            else => unreachable,
        }
        try testing.expectEqual(std.mem.readInt(u64, row[6..14], .little), id.toBits());
        try testing.expectEqual(row[14] != 0, world.contains(id.*));
        inline for (.{ Position, Velocity }, 0..) |T, n| {
            const start = 15 + 4 * n;
            const actual = if (world.get(id.*, T)) |v| v.x else std.math.minInt(i32);
            try testing.expectEqual(std.mem.readInt(i32, row[start..][0..4], .little), actual);
        }
    }
}
