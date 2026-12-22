const std = @import("std");
const testing = std.testing;
const Allocator = std.mem.Allocator;
const Entities = @import("entity.zig").Entities;
const Entity = @import("entity.zig").Entity;
const Tick = @import("tick.zig").Tick;
const Position = struct { x: i32 };
const Velocity = struct { x: i32 };

test "insert, replace, swap-remove and despawn only affect the target" {
    var w = try World.init(testing.allocator);
    defer w.deinit();
    const a = try w.spawn(.{ Position{ .x = 10 }, Velocity{ .x = 2 } });
    const b = try w.spawn(.{Position{ .x = 3 }});
    try testing.expectEqual(1, a.index());
    try w.insert(a, Position{ .x = 11 });
    try testing.expectEqual(11, w.get(a, Position).?.x);
    try testing.expect(w.remove(a, Position));
    try testing.expect(!w.remove(a, Position));
    try testing.expectEqual(3, w.get(b, Position).?.x);
    try testing.expect(w.despawn(a));
    try testing.expect(w.get(a, Velocity) == null);
    try testing.expectError(error.NoSuchEntity, w.insert(a, Velocity{ .x = 3 }));
    try testing.expect(!w.despawn(a));
}

test "resources are singleton components on live entities" {
    var w = try World.init(testing.allocator);
    defer w.deinit();
    try w.insertResource(Position{ .x = 4 });
    const id = w.resourceEntity(Position).?;
    try w.insertResource(Position{ .x = 5 });
    try testing.expectEqual(id, w.resourceEntity(Position).?);
    try testing.expectEqual(5, w.get(id, Position).?.x);
    try testing.expectEqual(5, w.resource(Position).?.x);
    try testing.expect(w.despawn(id));
    try testing.expect(w.resource(Position) == null);
}

test "comptime query joins required fields, optional fields and disabled entities" {
    var w = try World.init(testing.allocator);
    defer w.deinit();
    const a = try w.spawn(.{ Position{ .x = 1 }, Velocity{ .x = 2 } });
    _ = try w.spawn(.{Position{ .x = 4 }});
    const hidden = try w.spawn(.{ Position{ .x = 8 }, Disabled{} });
    var q = w.query(&.{ Entity, *Position, ?*const Velocity });
    var sum: i32 = 0;
    while (q.next()) |row| {
        if (row[2]) |v| row[1].x += v.x;
        sum += row[1].x;
    }
    try testing.expectEqual(7, sum);
    try testing.expectEqual(3, w.get(a, Position).?.x);
    var d = w.query(&.{ Entity, *const Disabled });
    try testing.expectEqual(hidden, d.next().?[0]);
    try testing.expect(d.next() == null);
}

test "failed bundle allocation never leaks or publishes a partial entity" {
    try testing.checkAllAllocationFailures(testing.allocator, struct {
        fn run(gpa: Allocator) !void {
            var w = try World.init(gpa);
            defer w.deinit();
            const count = w.entities.count;
            _ = w.spawn(.{ Position{ .x = 1 }, Velocity{ .x = 2 } }) catch |err| {
                try testing.expectEqual(count, w.entities.count);
                var q = w.query(&.{*const Position});
                try testing.expect(q.next() == null);
                return err;
            };
        }
    }.run, .{});
}

const storage = @import("storage.zig");
const Column = storage.Column;
pub const Disabled = struct {};
pub const DefaultQueryFilters = struct { exclude_disabled: bool = true };
pub const IsResource = struct { component: storage.Key };

pub const World = struct {
    gpa: Allocator,
    entities: Entities = .{},
    columns: std.AutoHashMapUnmanaged(storage.Key, Column) = .empty,
    tick: Tick = .{ .value = 1 },

    pub fn init(gpa: Allocator) !World {
        var w: World = .{ .gpa = gpa };
        errdefer w.deinit();
        try w.insertResource(DefaultQueryFilters{});
        return w;
    }

    pub fn deinit(self: *World) void {
        var it = self.columns.valueIterator();
        while (it.next()) |col| col.destroy(col.ptr, self.gpa);
        self.columns.deinit(self.gpa);
        self.entities.deinit(self.gpa);
        self.* = undefined;
    }

    fn ensure(self: *World, comptime T: type) !*storage.Store(T) {
        const key = storage.key(T);
        if (self.columns.get(key)) |col| return col.typed(T);
        const col = try Column.create(self.gpa, T);
        errdefer col.destroy(col.ptr, self.gpa);
        try self.columns.put(self.gpa, key, col);
        return col.typed(T);
    }

    fn store(self: *const World, comptime T: type) ?*storage.Store(T) {
        const col = self.columns.get(storage.key(T)) orelse return null;
        return col.typed(T);
    }

    pub fn contains(self: *const World, id: Entity) bool {
        return self.entities.contains(id);
    }

    /// All allocations precede ownership transfer, including for multi-component bundles.
    pub fn spawn(self: *World, bundle: anytype) !Entity {
        const id = try self.entities.spawn(self.gpa);
        errdefer _ = self.entities.despawn(id);
        inline for (bundle, 0..) |component, i| {
            const T = @TypeOf(component);
            inline for (0..i) |j| if (@TypeOf(bundle[j]) == T) @compileError("duplicate component in bundle: " ++ @typeName(T));
            try (try self.ensure(T)).prepare(self.gpa, id);
        }
        inline for (bundle) |component| {
            self.store(@TypeOf(component)).?.put(self.gpa, id, component, self.tick);
        }
        return id;
    }

    pub fn insert(self: *World, id: Entity, value: anytype) !void {
        if (!self.contains(id)) return error.NoSuchEntity;
        const s = try self.ensure(@TypeOf(value));
        try s.prepare(self.gpa, id);
        s.put(self.gpa, id, value, self.tick);
    }

    pub fn get(self: *const World, id: Entity, comptime T: type) ?*const T {
        const s = self.store(T) orelse return null;
        const entry = s.get(id) orelse return null;
        return &entry.value;
    }

    pub fn getMut(self: *World, id: Entity, comptime T: type) ?*T {
        const s = self.store(T) orelse return null;
        const entry = s.get(id) orelse return null;
        entry.ticks.changed = self.tick;
        return &entry.value;
    }

    pub fn remove(self: *World, id: Entity, comptime T: type) bool {
        const col = self.columns.get(storage.key(T)) orelse return false;
        return col.erase(col.ptr, self.gpa, id);
    }

    pub fn despawn(self: *World, id: Entity) bool {
        if (!self.entities.despawn(id)) return false;
        var it = self.columns.valueIterator();
        while (it.next()) |col| {
            if (col.resource == id) col.resource = null;
            _ = col.erase(col.ptr, self.gpa, id);
        }
        return true;
    }

    pub fn resourceEntity(self: *const World, comptime T: type) ?Entity {
        const col = self.columns.get(storage.key(T)) orelse return null;
        return col.resource;
    }

    pub fn insertResource(self: *World, value: anytype) !void {
        const T = @TypeOf(value);
        if (self.resourceEntity(T)) |id| return self.insert(id, value);
        const key = storage.key(T);
        const id = try self.spawn(.{ IsResource{ .component = key }, value });
        self.columns.getPtr(key).?.resource = id;
    }

    pub fn resource(self: *const World, comptime T: type) ?*const T {
        return self.get(self.resourceEntity(T) orelse return null, T);
    }

    pub fn resourceMut(self: *World, comptime T: type) ?*T {
        return self.getMut(self.resourceEntity(T) orelse return null, T);
    }

    pub fn initResource(self: *World, value: anytype) !void {
        if (self.resource(@TypeOf(value)) == null) try self.insertResource(value);
    }

    pub fn advanceTick(self: *World) Tick {
        const previous = self.tick;
        self.tick.value +%= 1;
        return previous;
    }

    pub fn ticks(self: *const World, id: Entity, comptime T: type) ?storage.Ticks {
        const s = self.store(T) orelse return null;
        const entry = s.get(id) orelse return null;
        return entry.ticks;
    }

    pub fn query(self: *World, comptime fields: []const type) Query(fields) {
        return Query(fields).init(self);
    }
};

fn pointer(comptime Field: type) type {
    const P = if (@typeInfo(Field) == .optional) @typeInfo(Field).optional.child else Field;
    if (@typeInfo(P) != .pointer or @typeInfo(P).pointer.size != .one)
        @compileError("query fields must be Entity, *T, *const T, or optional pointers");
    return P;
}

fn componentType(comptime Field: type) type {
    return @typeInfo(pointer(Field)).pointer.child;
}

fn writable(comptime Field: type) bool {
    return !@typeInfo(pointer(Field)).pointer.attrs.@"const";
}

/// The result tuple preserves each pointer's constness and optionality.
/// Structural changes invalidate iterators and borrowed component pointers.
pub fn Query(comptime fields: []const type) type {
    comptime var mentions_disabled = false;
    for (fields, 0..) |F, i| {
        if (F == Entity) continue;
        if (componentType(F) == Disabled) mentions_disabled = true;
        for (fields[0..i]) |G| {
            if (G != Entity and componentType(F) == componentType(G) and (writable(F) or writable(G)))
                @compileError("aliased mutable access to " ++ @typeName(componentType(F)));
        }
    }
    const check_disabled = !mentions_disabled;
    var columns: [fields.len]type = undefined;
    for (fields, 0..) |F, i| columns[i] = if (F == Entity) void else ?*storage.Store(componentType(F));
    const Columns = @Tuple(&columns);

    return struct {
        const Self = @This();
        pub const Row = @Tuple(fields);

        world: *World,
        stores: Columns = undefined,
        disabled: ?*storage.Store(Disabled) = null,
        source: ?usize = null,
        index: usize = 0,
        len: usize,

        fn init(w: *World) Self {
            var q: Self = .{ .world = w, .len = w.entities.slots.items.len };
            if (check_disabled) {
                if (w.resource(DefaultQueryFilters)) |filters| {
                    if (filters.exclude_disabled) q.disabled = w.store(Disabled);
                }
            }
            // Use the smallest required store to drive the join. Optional
            // fields must never restrict the set of candidate entities.
            inline for (fields, 0..) |F, i| {
                if (F == Entity) continue;
                q.stores[i] = w.store(componentType(F));
                if (@typeInfo(F) != .optional) {
                    const n = if (q.stores[i]) |s| s.dense.items.len else 0;
                    if (n <= q.len) {
                        q.source = i;
                        q.len = n;
                    }
                }
            }
            return q;
        }

        fn candidate(self: *const Self, i: usize) ?Entity {
            inline for (fields, 0..) |F, j| {
                if (F != Entity and @typeInfo(F) != .optional and self.source == j)
                    return self.stores[j].?.dense.items[i].id;
            }
            return self.world.entities.at(@intCast(i));
        }

        pub fn next(self: *Self) ?Row {
            outer: while (self.index < self.len) {
                const i = self.index;
                self.index += 1;
                const id = self.candidate(i) orelse continue;
                if (self.disabled) |d| if (d.get(id) != null) continue;
                var row: Row = undefined;
                inline for (fields, 0..) |F, j| {
                    if (F == Entity) {
                        row[j] = id;
                    } else {
                        const entry = if (self.stores[j]) |s| s.get(id) else null;
                        if (entry) |e| {
                            row[j] = &e.value;
                        } else if (@typeInfo(F) == .optional) {
                            row[j] = null;
                        } else continue :outer;
                    }
                }
                // Only matched rows count as mutable access.
                inline for (fields, 0..) |F, j| {
                    if (F != Entity and comptime writable(F)) {
                        if (self.stores[j]) |s| {
                            if (s.get(id)) |e| e.ticks.changed = self.world.tick;
                        }
                    }
                }
                return row;
            }
            return null;
        }
    };
}

test "mutable access only marks rows that match the entire query" {
    var w = try World.init(testing.allocator);
    defer w.deinit();
    const a = try w.spawn(.{Position{ .x = 1 }});
    const b = try w.spawn(.{ Position{ .x = 2 }, Velocity{ .x = 10 } });
    const first = w.advanceTick();
    var q = w.query(&.{ *Position, *const Velocity });
    while (q.next()) |row| row[0].x += row[1].x;
    try testing.expectEqual(first, w.ticks(a, Position).?.changed);
    try testing.expectEqual(first, w.ticks(b, Position).?.added);
    try testing.expectEqual(w.tick, w.ticks(b, Position).?.changed);
    try testing.expectEqual(first, w.ticks(b, Velocity).?.changed);
    try testing.expect(w.ticks(a, Velocity) == null);
    _ = w.advanceTick();
    try w.insert(b, Position{ .x = 3 });
    try testing.expectEqual(first, w.ticks(b, Position).?.added);
    try testing.expectEqual(w.tick, w.ticks(b, Position).?.changed);
}

test "optional-only query visits empty and resource entities, missing required column is empty" {
    var w = try World.init(testing.allocator);
    defer w.deinit();
    const empty = try w.spawn(.{});
    var missing = w.query(&.{*const Position});
    try testing.expect(missing.next() == null);
    var all = w.query(&.{ Entity, ?*const Velocity });
    try testing.expectEqual(w.resourceEntity(DefaultQueryFilters).?, all.next().?[0]);
    const row = all.next().?;
    try testing.expectEqual(empty, row[0]);
    try testing.expect(row[1] == null);
    try testing.expect(all.next() == null);
}

test "drop owned components exactly once on replace, remove, despawn and shutdown" {
    const Owned = struct {
        drops: *usize,
        pub fn bevyDeinit(self: *@This(), _: Allocator) void {
            self.drops.* += 1;
        }
    };
    var dropped: usize = 0;
    {
        var w = try World.init(testing.allocator);
        defer w.deinit();
        const owned = Owned{ .drops = &dropped };
        const a = try w.spawn(.{owned});
        const b = try w.spawn(.{owned});
        try w.insert(a, owned);
        try testing.expectEqual(1, dropped);
        try testing.expect(w.remove(a, Owned));
        try testing.expect(w.despawn(b));
        try testing.expectEqual(3, dropped);
        _ = try w.spawn(.{owned});
    }
    try testing.expectEqual(4, dropped);
}
