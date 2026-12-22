const std = @import("std");
const Timer = @import("bevy").time.Timer;

test "Bevy Timer state after every operation" {
    const trace: []const u8 = @embedFile("trace");
    const stride = 51;
    try std.testing.expectEqual(8192 * stride, trace.len);
    var t = Timer.init(0, .once);
    for (0..trace.len / stride) |i| {
        errdefer std.debug.print("first mismatch at operation {d}\n", .{i});
        const row = trace[i * stride ..][0..stride];
        const ns = std.mem.readInt(u64, row[1..9], .little);
        switch (row[0]) {
            0 => t.watch.paused = true,
            1 => t.watch.paused = false,
            2 => t.reset(),
            3 => t.finish(),
            4 => t.almostFinish(),
            5 => t.setMode(.once),
            6 => t.setMode(.repeating),
            7 => t.watch.elapsed_ns = ns,
            8, 9 => t.duration_ns = ns,
            else => t.tick(ns),
        }
        try std.testing.expectEqual(std.mem.readInt(u128, row[9..25], .little), t.watch.elapsed_ns);
        try std.testing.expectEqual(std.mem.readInt(u128, row[25..41], .little), t.remaining());
        try std.testing.expectEqual(std.mem.readInt(u32, row[41..45], .little), t.times_finished_this_tick);
        try std.testing.expectEqual(std.mem.readInt(u32, row[45..49], .little), @as(u32, @bitCast(t.fraction())));
        try std.testing.expectEqual(row[49] != 0, t.finished);
        try std.testing.expectEqual(row[50] != 0, t.watch.paused);
    }
}
