const std = @import("std");

pub fn build(b: *std.Build) void {
    const bevy = b.addModule("bevy", .{
        .root_source_file = b.path("zig/root.zig"),
        .target = b.standardTargetOptions(.{}),
        .optimize = b.standardOptimizeOption(.{}),
    });
    const tests = b.addTest(.{ .root_module = bevy });
    b.step("test", "Run Zig unit tests").dependOn(&b.addRunArtifact(tests).step);

    const rust = b.addSystemCommand(&.{ "rustc", "--edition=2024" });
    rust.addFileArg(b.path("zig/verify/timer.rs"));
    rust.addFileInput(b.path("crates/bevy_time/src/timer.rs"));
    rust.addFileInput(b.path("crates/bevy_time/src/stopwatch.rs"));
    rust.addArg("-o");
    const reference = b.addSystemCommand(&.{"env"});
    reference.addFileArg(rust.addOutputFileArg("timer-reference"));
    const parity = b.step("parity", "Compare the Zig port with upstream Rust");
    addComparison(b, bevy, parity, "zig/verify/timer.zig", reference);

    const ecs = b.addSystemCommand(&.{ "cargo", "run", "--quiet", "--manifest-path" });
    ecs.addFileArg(b.path("zig/verify/ecs/Cargo.toml"));
    // Cargo tracks all path dependencies, including edits to the upstream crates.
    ecs.has_side_effects = true;
    addComparison(b, bevy, parity, "zig/verify/ecs/world.zig", ecs);
}

fn addComparison(b: *std.Build, bevy: *std.Build.Module, parity: *std.Build.Step, path: []const u8, reference: *std.Build.Step.Run) void {
    const comparison = b.addTest(.{ .root_module = b.createModule(.{
        .root_source_file = b.path(path),
        .target = b.graph.host,
        .optimize = bevy.optimize,
        .imports = &.{.{ .name = "bevy", .module = bevy }},
    }) });
    comparison.root_module.addAnonymousImport("trace", .{ .root_source_file = reference.captureStdOut(.{}) });
    parity.dependOn(&b.addRunArtifact(comparison).step);
}
