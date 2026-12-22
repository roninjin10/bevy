const std = @import("std");
const testing = std.testing;

test "entity bits use inverted non-max index and high generation" {
    const id = Entity.init(42, 7).?;
    try testing.expectEqual(42, id.index());
    try testing.expectEqual(7, id.generation());
    try testing.expectEqual(0x00000007ffffffd5, id.toBits());
    try testing.expectEqual(id, Entity.fromBits(id.toBits()).?);
    try testing.expect(Entity.fromBits(1 << 32) == null);
    try testing.expect(Entity.init(0xffffffff, 0) == null);
    try testing.expectEqual(1, Entity.placeholder.toBits());
}

test "entity display and parse round trip and reject malformed IDs" {
    const id = Entity.init(15, 34).?;
    try testing.expectFmt("15v34", "{f}", .{id});
    try testing.expectFmt("PLACEHOLDER", "{f}", .{Entity.placeholder});
    try testing.expectEqual(id, try Entity.parse("15v34"));
    try testing.expectEqual(Entity.placeholder, try Entity.parse("PLACEHOLDER"));
    inline for (.{ "", "v0", "v", "0v", "3v0v0", "2_0v0", "4294967295v0", "0v4294967296", "-1v1" }) |bad|
        try testing.expectError(error.InvalidEntity, Entity.parse(bad));
}

test "despawned IDs wait for the next flush then recycle in reverse order" {
    var pool: Entities = .{};
    defer pool.deinit(testing.allocator);
    var ids: [129]Entity = undefined;
    for (&ids) |*id| id.* = try pool.spawn(testing.allocator);
    for (ids[0..128]) |id| try testing.expect(pool.despawn(id));
    try testing.expect(!pool.despawn(ids[0]));
    try testing.expectEqual(129, (try pool.spawn(testing.allocator)).index());
    try testing.expect(pool.despawn(ids[128]));
    const recycled = try pool.spawn(testing.allocator);
    try testing.expectEqual(127, recycled.index());
    try testing.expectEqual(1, recycled.generation());
    try testing.expect(pool.contains(recycled));
    try testing.expect(!pool.contains(ids[127]));
    try testing.expectEqual(2, pool.count);
}

/// Opaque identity with the same bit layout as Entity::to_bits.
pub const Entity = enum(u64) {
    placeholder = 1,
    _,

    pub fn init(idx: u32, version: u32) ?Entity {
        if (idx == std.math.maxInt(u32)) return null;
        return @fromBackingInt(@intCast((@as(u64, version) << 32) | ~idx));
    }

    pub fn toBits(self: Entity) u64 {
        return @backingInt(self);
    }

    pub fn fromBits(bits: u64) ?Entity {
        if (@as(u32, @truncate(bits)) == 0) return null;
        return @fromBackingInt(@intCast(bits));
    }

    pub fn index(self: Entity) u32 {
        return ~@as(u32, @truncate(self.toBits()));
    }

    pub fn generation(self: Entity) u32 {
        return @truncate(self.toBits() >> 32);
    }

    pub fn format(self: Entity, w: *std.Io.Writer) std.Io.Writer.Error!void {
        if (self == .placeholder) return w.writeAll("PLACEHOLDER");
        try w.print("{d}v{d}", .{ self.index(), self.generation() });
    }

    fn number(s: []const u8) !u32 {
        const digits = if (s.len != 0 and s[0] == '+') s[1..] else s;
        for (digits) |c| if (!std.ascii.isDigit(c)) return error.InvalidEntity;
        return std.fmt.parseUnsigned(u32, digits, 10) catch error.InvalidEntity;
    }

    pub fn parse(s: []const u8) !Entity {
        if (std.mem.eql(u8, s, "PLACEHOLDER")) return .placeholder;
        const at = std.mem.findScalar(u8, s, 'v') orelse return error.InvalidEntity;
        return init(try number(s[0..at]), try number(s[at + 1 ..])) orelse error.InvalidEntity;
    }
};

/// Single-writer allocator. Vacant slots store the free-list links, so
/// despawning never allocates and cannot fail halfway through removal.
pub const Entities = struct {
    const Slot = struct {
        generation: u32 = 0,
        live: bool = true,
        next: ?u32 = null,
    };
    slots: std.ArrayList(Slot) = .empty,
    count: u32 = 0,
    available: ?u32 = null,
    pending_head: ?u32 = null,
    pending_tail: ?u32 = null,
    pending_count: u8 = 0,

    pub fn deinit(self: *Entities, gpa: std.mem.Allocator) void {
        self.slots.deinit(gpa);
    }

    pub fn at(self: *const Entities, idx: u32) ?Entity {
        if (idx >= self.slots.items.len) return null;
        const slot = self.slots.items[idx];
        return if (slot.live) Entity.init(idx, slot.generation) else null;
    }

    pub fn contains(self: *const Entities, id: Entity) bool {
        return self.at(id.index()) == id;
    }

    pub fn spawn(self: *Entities, gpa: std.mem.Allocator) !Entity {
        const idx = if (self.available) |idx| blk: {
            const slot = &self.slots.items[idx];
            self.available = slot.next;
            slot.live = true;
            slot.next = null;
            break :blk idx;
        } else blk: {
            const len = self.slots.items.len;
            if (len == std.math.maxInt(u32)) return error.TooManyEntities;
            try self.slots.append(gpa, .{});
            break :blk @as(u32, @intCast(len));
        };
        self.count += 1;
        return self.at(idx).?;
    }

    pub fn despawn(self: *Entities, id: Entity) bool {
        if (!self.contains(id)) return false;
        if (self.pending_count == 128) {
            self.slots.items[self.pending_tail.?].next = self.available;
            self.available = self.pending_head;
            self.pending_count = 0;
            self.pending_head = null;
        }
        const idx = id.index();
        if (self.pending_count == 0) self.pending_tail = idx;
        self.slots.items[idx] = .{ .live = false, .generation = id.generation() +% 1, .next = self.pending_head };
        self.pending_head = idx;
        self.pending_count += 1;
        self.count -= 1;
        return true;
    }
};
