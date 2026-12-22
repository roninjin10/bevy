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

    for ([_][]const u8{ "ecs", "app" }, [_][]const u8{ "world", "app" }) |bin, file| {
        const run = b.addSystemCommand(&.{ "cargo", "run", "--quiet", "--bin", bin, "--manifest-path" });
        run.addFileArg(b.path("zig/verify/ecs/Cargo.toml"));
        // Let Cargo track changes in all upstream path dependencies.
        run.has_side_effects = true;
        addComparison(b, bevy, parity, b.fmt("zig/verify/ecs/{s}.zig", .{file}), run);
    }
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
