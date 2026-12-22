const world = @import("ecs/world.zig");
pub const Entity = @import("ecs/entity.zig").Entity;
pub const Tick = @import("ecs/tick.zig").Tick;
pub const World = world.World;
pub const Query = world.Query;
pub const Disabled = world.Disabled;
pub const DefaultQueryFilters = world.DefaultQueryFilters;
pub const IsResource = world.IsResource;

test {
    _ = Entity;
    _ = Tick;
    _ = World;
}
