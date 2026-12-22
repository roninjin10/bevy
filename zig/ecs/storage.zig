const std = @import("std");
const Allocator = std.mem.Allocator;
const Entity = @import("entity.zig").Entity;
const Tick = @import("tick.zig").Tick;

/// A unique, address-stable token per specialization. Never serialized.
pub const Key = *const u8;
pub fn key(comptime T: type) Key {
    return &struct {
        const Component = T;
        var token: u8 = 0;
    }.token;
}

pub const Ticks = struct {
    added: Tick,
    changed: Tick,
};

/// Only destruction and despawn need dispatch without knowing the type.
pub const Column = struct {
    ptr: *anyopaque,
    destroy: *const fn (*anyopaque, Allocator) void,
    erase: *const fn (*anyopaque, Allocator, Entity) bool,
    resource: ?Entity = null,

    pub fn create(gpa: Allocator, comptime T: type) !Column {
        const S = Store(T);
        const ptr = try gpa.create(S);
        ptr.* = .{};
        return .{ .ptr = ptr, .destroy = S.destroy, .erase = S.erase };
    }

    pub fn typed(self: Column, comptime T: type) *Store(T) {
        return @ptrCast(@alignCast(self.ptr));
    }
};

pub fn Store(comptime T: type) type {
    return struct {
        const Self = @This();
        pub const Entry = struct { id: Entity, value: T, ticks: Ticks };
        const vacant = std.math.maxInt(u32);
        sparse: std.ArrayList(u32) = .empty,
        dense: std.ArrayList(Entry) = .empty,

        fn drop(gpa: Allocator, value: *T) void {
            switch (@typeInfo(T)) {
                .@"struct", .@"union", .@"enum", .@"opaque" => if (@hasDecl(T, "bevyDeinit")) value.bevyDeinit(gpa),
                else => {},
            }
        }

        fn destroy(ptr: *anyopaque, gpa: Allocator) void {
            const self: *Self = @ptrCast(@alignCast(ptr));
            for (self.dense.items) |*entry| drop(gpa, &entry.value);
            self.dense.deinit(gpa);
            self.sparse.deinit(gpa);
            gpa.destroy(self);
        }

        pub fn get(self: *Self, id: Entity) ?*Entry {
            if (id.index() >= self.sparse.items.len) return null;
            const i = self.sparse.items[id.index()];
            if (i == vacant) return null;
            const entry = &self.dense.items[i];
            return if (entry.id == id) entry else null;
        }

        pub fn prepare(self: *Self, gpa: Allocator, id: Entity) !void {
            const old = self.sparse.items.len;
            if (id.index() >= old) {
                try self.sparse.resize(gpa, @as(usize, id.index()) + 1);
                @memset(self.sparse.items[old..], vacant);
            }
            if (self.sparse.items[id.index()] == vacant) try self.dense.ensureUnusedCapacity(gpa, 1);
        }

        pub fn put(self: *Self, gpa: Allocator, id: Entity, value: T, tick: Tick) void {
            if (self.get(id)) |entry| {
                drop(gpa, &entry.value);
                entry.value = value;
                entry.ticks.changed = tick;
                return;
            }
            self.sparse.items[id.index()] = @intCast(self.dense.items.len);
            self.dense.appendAssumeCapacity(.{ .id = id, .value = value, .ticks = .{ .added = tick, .changed = tick } });
        }

        fn erase(ptr: *anyopaque, gpa: Allocator, id: Entity) bool {
            const self: *Self = @ptrCast(@alignCast(ptr));
            const entry = self.get(id) orelse return false;
            const i = self.sparse.items[id.index()];
            drop(gpa, &entry.value);
            _ = self.dense.swapRemove(i);
            self.sparse.items[id.index()] = vacant;
            if (i < self.dense.items.len) self.sparse.items[self.dense.items[i].id.index()] = i;
            return true;
        }
    };
}
